//! Post-pipeline image export: format encoding (PNG, JPEG, lossless WebP),
//! solid-background compositing, subject-bounds cropping, padding, and square canvas.

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::webp::WebPEncoder;
use image::{ExtendedColorType, ImageEncoder, Rgb, RgbImage, Rgba, RgbaImage};

use crate::error::CoreError;

/// Default alpha threshold for subject bounding-box detection (`> 16`, ~6.3% opacity).
///
/// Chosen to match the 0.06 low-confidence haze suppression floor in `refine_mask_guided`
/// (`0.06 * 255 = 15.3`), preventing faint residual haze from inflating the crop box
/// while preserving fine semi-transparent hair and fur strands.
pub const DEFAULT_CROP_ALPHA_THRESHOLD: u8 = 16;

/// Default JPEG quality (1..=100).
pub const DEFAULT_JPEG_QUALITY: u8 = 90;

static EXPORT_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Supported output file formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportFormat {
    /// Lossless PNG (supports transparency and solid backgrounds).
    #[default]
    Png,
    /// Lossy JPEG with configurable quality 1..=100 (requires solid background).
    Jpeg,
    /// Lossless VP8L WebP via pure-Rust `image-webp` (supports transparency and solid backgrounds).
    WebP,
}

impl ExportFormat {
    /// Canonical lowercase file extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
        }
    }

    /// Human-readable uppercase label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::WebP => "WebP",
        }
    }

    /// Parses a format string (`png`, `jpg`, `jpeg`, `webp`), case-insensitively.
    pub fn parse_str(raw: &str) -> Result<Self, CoreError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "png" => Ok(Self::Png),
            "jpg" | "jpeg" => Ok(Self::Jpeg),
            "webp" => Ok(Self::WebP),
            other => Err(CoreError::InvalidExportOption(format!(
                "Unsupported output format '{other}'. Expected png, jpeg, or webp."
            ))),
        }
    }
}

/// Output background fill mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportBackground {
    /// Preserve transparent alpha channel (PNG and WebP only).
    #[default]
    Transparent,
    /// Composite cutout onto a solid sRGB color `[R, G, B]`.
    SolidRgb([u8; 3]),
}

impl ExportBackground {
    /// Parses `"transparent"` or a 6-digit hex color (`#RRGGBB` or `RRGGBB`).
    pub fn parse_str(raw: &str) -> Result<Self, CoreError> {
        let trimmed = raw.trim();
        if trimmed.eq_ignore_ascii_case("transparent") {
            return Ok(Self::Transparent);
        }
        parse_hex_rgb(trimmed).map(Self::SolidRgb)
    }
}

/// Parses a 6-digit hex color (`#RRGGBB` or `RRGGBB`) into `[R, G, B]`.
pub fn parse_hex_rgb(raw: &str) -> Result<[u8; 3], CoreError> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(CoreError::InvalidExportOption(format!(
            "Invalid background color '{trimmed}'. Expected 'transparent' or a hex color like '#ffffff'."
        )));
    }
    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| {
        CoreError::InvalidExportOption(format!("Invalid red channel in '{trimmed}'"))
    })?;
    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| {
        CoreError::InvalidExportOption(format!("Invalid green channel in '{trimmed}'"))
    })?;
    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| {
        CoreError::InvalidExportOption(format!("Invalid blue channel in '{trimmed}'"))
    })?;
    Ok([r, g, b])
}

/// Subject-bounds cropping and canvas-squaring configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropOptions {
    /// Padding around the subject bounding box as a percentage of the subject's longer side (`0.0..=100.0`).
    pub padding_percent: f32,
    /// Minimum alpha value (exclusive: `alpha > alpha_threshold`) considered part of the subject.
    pub alpha_threshold: u8,
    /// When true, extends the shorter axis symmetrically with the background color to form a square canvas.
    pub square: bool,
}

impl Default for CropOptions {
    fn default() -> Self {
        Self {
            padding_percent: 0.0,
            alpha_threshold: DEFAULT_CROP_ALPHA_THRESHOLD,
            square: false,
        }
    }
}

/// Full post-pipeline export configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExportOptions {
    /// Output file format (PNG, JPEG, or lossless WebP).
    pub format: ExportFormat,
    /// Background mode (transparent or solid RGB).
    pub background: ExportBackground,
    /// Optional subject-bounds crop and padding.
    pub crop: Option<CropOptions>,
    /// JPEG encoder quality in `1..=100` (ignored for PNG/WebP).
    pub jpeg_quality: u8,
    /// WebP lossless mode. `image 0.25.10` (`image-webp 0.2.4`) only supports lossless VP8L.
    pub webp_lossless: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            format: ExportFormat::Png,
            background: ExportBackground::Transparent,
            crop: None,
            jpeg_quality: DEFAULT_JPEG_QUALITY,
            webp_lossless: true,
        }
    }
}

impl ExportOptions {
    /// Validates option combinations and numeric bounds before encoding.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.format == ExportFormat::Jpeg && self.background == ExportBackground::Transparent {
            return Err(CoreError::InvalidExportOption(
                "JPEG does not support transparent backgrounds. Choose a solid background (for example #ffffff) or use PNG or WebP."
                    .to_string(),
            ));
        }

        if self.jpeg_quality == 0 || self.jpeg_quality > 100 {
            return Err(CoreError::InvalidExportOption(format!(
                "JPEG quality {} is out of range. Expected a value between 1 and 100.",
                self.jpeg_quality
            )));
        }

        if self.format == ExportFormat::WebP && !self.webp_lossless {
            return Err(CoreError::InvalidExportOption(
                "Lossy WebP is not supported by the built-in pure-Rust encoder (lossless WebP only)."
                    .to_string(),
            ));
        }

        if let Some(crop) = self.crop {
            if !crop.padding_percent.is_finite() || !(0.0..=100.0).contains(&crop.padding_percent) {
                return Err(CoreError::InvalidExportOption(format!(
                    "Crop padding {}% is out of range. Expected a finite value between 0 and 100.",
                    crop.padding_percent
                )));
            }
        }

        Ok(())
    }

    /// Returns true if the options represent the bit-for-bit default transparent PNG path.
    #[must_use]
    pub fn is_default_transparent_png(&self) -> bool {
        self.format == ExportFormat::Png
            && self.background == ExportBackground::Transparent
            && self.crop.is_none()
    }
}

/// Inclusive pixel bounding box of the detected foreground subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundingBox {
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
}

impl BoundingBox {
    /// Width of the bounding box in pixels.
    #[must_use]
    pub const fn width(self) -> u32 {
        self.max_x - self.min_x + 1
    }

    /// Height of the bounding box in pixels.
    #[must_use]
    pub const fn height(self) -> u32 {
        self.max_y - self.min_y + 1
    }

    /// Longer side of the bounding box in pixels.
    #[must_use]
    pub fn longer_side(self) -> u32 {
        self.width().max(self.height())
    }
}

/// Concrete crop and placement plan in source and destination coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CropPlan {
    /// Top-left X in source image.
    pub src_x: u32,
    /// Top-left Y in source image.
    pub src_y: u32,
    /// Width copied from source image.
    pub src_w: u32,
    /// Height copied from source image.
    pub src_h: u32,
    /// Final output canvas width.
    pub out_w: u32,
    /// Final output canvas height.
    pub out_h: u32,
    /// Destination X offset inside the output canvas (non-zero when squared).
    pub dst_x: u32,
    /// Destination Y offset inside the output canvas (non-zero when squared).
    pub dst_y: u32,
}

/// Result metadata returned after exporting an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportResult {
    /// Exported image width in pixels.
    pub width: u32,
    /// Exported image height in pixels.
    pub height: u32,
    /// Number of bytes written to the output file.
    pub bytes_written: u64,
}

/// Finds the tight bounding box of all pixels with `alpha > alpha_threshold`.
///
/// Returns `None` if the image is empty or no pixel exceeds `alpha_threshold`.
#[must_use]
pub fn find_subject_bounds(image: &RgbaImage, alpha_threshold: u8) -> Option<BoundingBox> {
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return None;
    }

    let raw = image.as_raw();
    let w_usize = w as usize;
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;

    for y in 0..h {
        let row_base = (y as usize) * w_usize * 4;
        for x in 0..w {
            let alpha = raw[row_base + (x as usize) * 4 + 3];
            if alpha > alpha_threshold {
                found = true;
                if x < min_x {
                    min_x = x;
                }
                if x > max_x {
                    max_x = x;
                }
                if y < min_y {
                    min_y = y;
                }
                if y > max_y {
                    max_y = y;
                }
            }
        }
    }

    if found {
        Some(BoundingBox {
            min_x,
            min_y,
            max_x,
            max_y,
        })
    } else {
        None
    }
}

/// Computes the crop and optional square-canvas placement plan for an image.
///
/// Padding is computed as a percentage of the subject bounding box's longer side
/// and clamped to the source image bounds. When `crop.square` is true, the shorter
/// side of the clamped crop is extended symmetrically with the background color
/// to produce a square output canvas.
pub fn compute_crop_plan(image: &RgbaImage, crop: CropOptions) -> Result<CropPlan, CoreError> {
    let (img_w, img_h) = image.dimensions();
    let bbox = find_subject_bounds(image, crop.alpha_threshold).ok_or(CoreError::EmptySubject {
        alpha_threshold: crop.alpha_threshold,
    })?;

    let pad = ((bbox.longer_side() as f64) * (crop.padding_percent as f64) / 100.0).round() as u32;

    let x0 = bbox.min_x.saturating_sub(pad);
    let y0 = bbox.min_y.saturating_sub(pad);
    let x1 = bbox.max_x.saturating_add(pad).min(img_w - 1);
    let y1 = bbox.max_y.saturating_add(pad).min(img_h - 1);

    let src_w = x1 - x0 + 1;
    let src_h = y1 - y0 + 1;

    if crop.square {
        let side = src_w.max(src_h);
        let dst_x = (side - src_w) / 2;
        let dst_y = (side - src_h) / 2;
        Ok(CropPlan {
            src_x: x0,
            src_y: y0,
            src_w,
            src_h,
            out_w: side,
            out_h: side,
            dst_x,
            dst_y,
        })
    } else {
        Ok(CropPlan {
            src_x: x0,
            src_y: y0,
            src_w,
            src_h,
            out_w: src_w,
            out_h: src_h,
            dst_x: 0,
            dst_y: 0,
        })
    }
}

/// Composites a single straight-alpha foreground pixel over an opaque sRGB background.
///
/// `apply_mask_with_refinement` stores **straight (unpremultiplied)** RGB channels whose
/// semi-transparent boundary pixels have already been color-defringed toward the nearest
/// solid foreground. Using straight-alpha Porter-Duff Source-Over
/// `out = round((fg * a + bg * (255 - a)) / 255)` preserves those defringed foreground
/// colors without dark or light haloing; treating the channels as premultiplied would
/// either double-darken or clip semi-transparent edges.
#[inline]
#[must_use]
pub const fn composite_straight_alpha_pixel(fg: [u8; 4], bg: [u8; 3]) -> [u8; 3] {
    let a = fg[3] as u32;
    if a == 255 {
        return [fg[0], fg[1], fg[2]];
    }
    if a == 0 {
        return bg;
    }
    let inv = 255 - a;
    let r = ((fg[0] as u32) * a + (bg[0] as u32) * inv + 127) / 255;
    let g = ((fg[1] as u32) * a + (bg[1] as u32) * inv + 127) / 255;
    let b = ((fg[2] as u32) * a + (bg[2] as u32) * inv + 127) / 255;
    [r as u8, g as u8, b as u8]
}

/// Extracts and composites the planned region onto an opaque `RgbImage` without creating
/// any full-size intermediate copy.
#[must_use]
pub fn build_cropped_rgb(image: &RgbaImage, plan: CropPlan, bg: [u8; 3]) -> RgbImage {
    let mut out = RgbImage::from_pixel(plan.out_w, plan.out_h, Rgb(bg));
    let src_w_total = image.width() as usize;
    let src_raw = image.as_raw();
    let dst_w_total = plan.out_w as usize;
    let dst_raw = out.as_mut();

    for row in 0..plan.src_h {
        let src_row_base = ((plan.src_y + row) as usize * src_w_total + plan.src_x as usize) * 4;
        let dst_row_base = ((plan.dst_y + row) as usize * dst_w_total + plan.dst_x as usize) * 3;
        for col in 0..plan.src_w as usize {
            let s = src_row_base + col * 4;
            let d = dst_row_base + col * 3;
            let blended = composite_straight_alpha_pixel(
                [src_raw[s], src_raw[s + 1], src_raw[s + 2], src_raw[s + 3]],
                bg,
            );
            dst_raw[d] = blended[0];
            dst_raw[d + 1] = blended[1];
            dst_raw[d + 2] = blended[2];
        }
    }

    out
}

/// Extracts the planned region into a transparent `RgbaImage` without creating any full-size
/// intermediate copy.
#[must_use]
pub fn build_cropped_rgba(image: &RgbaImage, plan: CropPlan) -> RgbaImage {
    let mut out = RgbaImage::from_pixel(plan.out_w, plan.out_h, Rgba([0, 0, 0, 0]));
    let src_w_total = image.width() as usize;
    let src_raw = image.as_raw();
    let dst_w_total = plan.out_w as usize;
    let dst_raw = out.as_mut();
    let row_bytes = (plan.src_w as usize) * 4;

    for row in 0..plan.src_h {
        let src_start = ((plan.src_y + row) as usize * src_w_total + plan.src_x as usize) * 4;
        let dst_start = ((plan.dst_y + row) as usize * dst_w_total + plan.dst_x as usize) * 4;
        dst_raw[dst_start..dst_start + row_bytes]
            .copy_from_slice(&src_raw[src_start..src_start + row_bytes]);
    }

    out
}

/// Encodes `image` according to `options` directly into `writer`, stripping EXIF and ICC metadata.
///
/// Returns the exported `(width, height)` in pixels.
pub fn export_image_to_writer<W: Write>(
    image: &RgbaImage,
    writer: W,
    options: &ExportOptions,
) -> Result<(u32, u32), CoreError> {
    options.validate()?;

    let (img_w, img_h) = image.dimensions();
    if img_w == 0 || img_h == 0 {
        return Err(CoreError::InvalidExportOption(
            "Cannot export an empty 0x0 image.".to_string(),
        ));
    }

    let plan = match options.crop {
        Some(crop) => compute_crop_plan(image, crop)?,
        None => CropPlan {
            src_x: 0,
            src_y: 0,
            src_w: img_w,
            src_h: img_h,
            out_w: img_w,
            out_h: img_h,
            dst_x: 0,
            dst_y: 0,
        },
    };

    match options.background {
        ExportBackground::Transparent => {
            if options.crop.is_none() {
                encode_rgba_slice(image.as_raw(), img_w, img_h, options, writer)?;
                Ok((img_w, img_h))
            } else {
                let cropped = build_cropped_rgba(image, plan);
                encode_rgba_slice(cropped.as_raw(), plan.out_w, plan.out_h, options, writer)?;
                Ok((plan.out_w, plan.out_h))
            }
        }
        ExportBackground::SolidRgb(bg) => {
            let rgb = build_cropped_rgb(image, plan, bg);
            encode_rgb_slice(rgb.as_raw(), plan.out_w, plan.out_h, options, writer)?;
            Ok((plan.out_w, plan.out_h))
        }
    }
}

fn encode_rgba_slice<W: Write>(
    raw: &[u8],
    width: u32,
    height: u32,
    options: &ExportOptions,
    writer: W,
) -> Result<(), CoreError> {
    match options.format {
        ExportFormat::Png => {
            let encoder = PngEncoder::new(writer);
            encoder
                .write_image(raw, width, height, ExtendedColorType::Rgba8)
                .map_err(|e| CoreError::ImageEncode {
                    format: "PNG",
                    reason: e.to_string(),
                })
        }
        ExportFormat::WebP => {
            let encoder = WebPEncoder::new_lossless(writer);
            encoder
                .write_image(raw, width, height, ExtendedColorType::Rgba8)
                .map_err(|e| CoreError::ImageEncode {
                    format: "WebP",
                    reason: e.to_string(),
                })
        }
        ExportFormat::Jpeg => Err(CoreError::InvalidExportOption(
            "JPEG does not support transparent backgrounds.".to_string(),
        )),
    }
}

fn encode_rgb_slice<W: Write>(
    raw: &[u8],
    width: u32,
    height: u32,
    options: &ExportOptions,
    writer: W,
) -> Result<(), CoreError> {
    match options.format {
        ExportFormat::Png => {
            let encoder = PngEncoder::new(writer);
            encoder
                .write_image(raw, width, height, ExtendedColorType::Rgb8)
                .map_err(|e| CoreError::ImageEncode {
                    format: "PNG",
                    reason: e.to_string(),
                })
        }
        ExportFormat::Jpeg => {
            let encoder = JpegEncoder::new_with_quality(writer, options.jpeg_quality);
            encoder
                .write_image(raw, width, height, ExtendedColorType::Rgb8)
                .map_err(|e| CoreError::ImageEncode {
                    format: "JPEG",
                    reason: e.to_string(),
                })
        }
        ExportFormat::WebP => {
            let encoder = WebPEncoder::new_lossless(writer);
            encoder
                .write_image(raw, width, height, ExtendedColorType::Rgb8)
                .map_err(|e| CoreError::ImageEncode {
                    format: "WebP",
                    reason: e.to_string(),
                })
        }
    }
}

/// Atomically exports `image` to `output_path` using a sibling temporary file + rename.
pub fn export_image_to_path(
    image: &RgbaImage,
    output_path: &Path,
    options: &ExportOptions,
    overwrite: bool,
) -> Result<ExportResult, CoreError> {
    options.validate()?;

    let output_dir = output_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !output_dir.exists() {
        fs::create_dir_all(output_dir)?;
    }

    let file_stem = output_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let pid = std::process::id();
    let seq = EXPORT_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let ext = options.format.extension();
    let temp_path = output_dir.join(format!(".{file_stem}.tmp.{pid}.{seq}.{ext}"));

    let dims = {
        let file = File::create(&temp_path)?;
        let mut writer = BufWriter::new(file);
        match export_image_to_writer(image, &mut writer, options) {
            Ok(dims) => {
                if let Err(e) = writer.flush() {
                    let _ = fs::remove_file(&temp_path);
                    return Err(CoreError::Io(e));
                }
                dims
            }
            Err(e) => {
                let _ = fs::remove_file(&temp_path);
                return Err(e);
            }
        }
    };

    let bytes_written = fs::metadata(&temp_path).map(|m| m.len()).unwrap_or(0);

    if overwrite && output_path.exists() {
        let _ = fs::remove_file(output_path);
    }

    if let Err(e) = fs::rename(&temp_path, output_path) {
        let _ = fs::remove_file(&temp_path);
        return Err(CoreError::Io(e));
    }

    Ok(ExportResult {
        width: dims.0,
        height: dims.1,
        bytes_written,
    })
}

/// Formats a deterministic output filename for a given stem, source extension, collision flag,
/// and target export format.
///
/// When `colliding` is true and `input_ext` is non-empty, returns `<stem>_<ext>.<newext>`.
/// Otherwise returns `<stem>.<newext>`.
#[must_use]
pub fn format_output_filename(
    stem: &str,
    input_ext: &str,
    colliding: bool,
    format: ExportFormat,
) -> String {
    let out_ext = format.extension();
    let lower_in_ext = input_ext.to_ascii_lowercase();
    if colliding && !lower_in_ext.is_empty() {
        format!("{stem}_{lower_in_ext}.{out_ext}")
    } else {
        format!("{stem}.{out_ext}")
    }
}

/// Returns true if two paths resolve to the same file on disk, including when the destination
/// does not exist yet or differs only by ASCII case on Windows.
#[must_use]
pub fn paths_refer_to_same_file(path_a: &Path, path_b: &Path) -> bool {
    if path_a == path_b {
        return true;
    }

    let norm_a = normalize_for_comparison(path_a);
    let norm_b = normalize_for_comparison(path_b);

    #[cfg(windows)]
    {
        norm_a
            .to_string_lossy()
            .eq_ignore_ascii_case(&norm_b.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        norm_a == norm_b
    }
}

fn normalize_for_comparison(path: &Path) -> std::path::PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return canon;
    }
    if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
        let parent_dir = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        if let Ok(canon_parent) = fs::canonicalize(parent_dir) {
            return canon_parent.join(name);
        }
    }
    path.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn make_synthetic_subject(w: u32, h: u32, rect: (u32, u32, u32, u32), alpha: u8) -> RgbaImage {
        let mut img = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
        for y in rect.1..=rect.3 {
            for x in rect.0..=rect.2 {
                img.put_pixel(x, y, Rgba([200, 100, 50, alpha]));
            }
        }
        img
    }

    #[test]
    fn bounding_box_respects_alpha_threshold() {
        let mut img = make_synthetic_subject(20, 20, (5, 6, 10, 12), 255);
        // Add low-alpha haze outside the subject that must be ignored.
        img.put_pixel(1, 1, Rgba([255, 255, 255, DEFAULT_CROP_ALPHA_THRESHOLD]));
        img.put_pixel(19, 19, Rgba([255, 255, 255, 5]));

        let bbox = find_subject_bounds(&img, DEFAULT_CROP_ALPHA_THRESHOLD).unwrap();
        assert_eq!(
            bbox,
            BoundingBox {
                min_x: 5,
                min_y: 6,
                max_x: 10,
                max_y: 12,
            }
        );
        assert_eq!(bbox.width(), 6);
        assert_eq!(bbox.height(), 7);
        assert_eq!(bbox.longer_side(), 7);
    }

    #[test]
    fn empty_subject_returns_friendly_error() {
        let img = make_synthetic_subject(16, 16, (2, 2, 8, 8), DEFAULT_CROP_ALPHA_THRESHOLD);
        let err = compute_crop_plan(&img, CropOptions::default()).unwrap_err();
        assert!(matches!(
            err,
            CoreError::EmptySubject {
                alpha_threshold: DEFAULT_CROP_ALPHA_THRESHOLD
            }
        ));
        assert!(err.to_string().contains("empty cutout"));
    }

    #[test]
    fn padding_clamps_to_canvas_when_not_square() {
        // 20x10 image with subject at x=2..=11 (w=10), y=1..=4 (h=4). Longer side = 10.
        // 50% padding => 5px on each side.
        // x0 = 2-5 -> 0, y0 = 1-5 -> 0, x1 = 11+5 = 16, y1 = 4+5 = 9.
        let img = make_synthetic_subject(20, 10, (2, 1, 11, 4), 255);
        let plan = compute_crop_plan(
            &img,
            CropOptions {
                padding_percent: 50.0,
                alpha_threshold: DEFAULT_CROP_ALPHA_THRESHOLD,
                square: false,
            },
        )
        .unwrap();

        assert_eq!(plan.src_x, 0);
        assert_eq!(plan.src_y, 0);
        assert_eq!(plan.src_w, 17);
        assert_eq!(plan.src_h, 10);
        assert_eq!(plan.out_w, 17);
        assert_eq!(plan.out_h, 10);
        assert_eq!(plan.dst_x, 0);
        assert_eq!(plan.dst_y, 0);
    }

    #[test]
    fn square_padding_extends_shorter_axis_with_background() {
        // 30x20 image with tall subject x=10..=13 (w=4), y=2..=17 (h=16). Padding 0%.
        let img = make_synthetic_subject(30, 20, (10, 2, 13, 17), 255);
        let plan = compute_crop_plan(
            &img,
            CropOptions {
                padding_percent: 0.0,
                alpha_threshold: DEFAULT_CROP_ALPHA_THRESHOLD,
                square: true,
            },
        )
        .unwrap();

        assert_eq!(plan.src_w, 4);
        assert_eq!(plan.src_h, 16);
        assert_eq!(plan.out_w, 16);
        assert_eq!(plan.out_h, 16);
        assert_eq!(plan.dst_x, 6);
        assert_eq!(plan.dst_y, 0);

        let rgb = build_cropped_rgb(&img, plan, [0, 255, 0]);
        assert_eq!(rgb.dimensions(), (16, 16));
        // Left padding column is pure saturated green background.
        assert_eq!(rgb.get_pixel(0, 0), &Rgb([0, 255, 0]));
        // Centered subject pixel is preserved.
        assert_eq!(rgb.get_pixel(6, 0), &Rgb([200, 100, 50]));
        assert_eq!(rgb.get_pixel(9, 15), &Rgb([200, 100, 50]));
        assert_eq!(rgb.get_pixel(10, 15), &Rgb([0, 255, 0]));
    }

    #[test]
    fn compositing_math_matches_straight_alpha_on_synthetic_pixels() {
        // Fully transparent -> exact background
        assert_eq!(
            composite_straight_alpha_pixel([255, 0, 0, 0], [0, 255, 0]),
            [0, 255, 0]
        );
        // Fully opaque -> exact foreground
        assert_eq!(
            composite_straight_alpha_pixel([123, 45, 67, 255], [255, 255, 255]),
            [123, 45, 67]
        );
        // 50% alpha (128/255) red over white [255, 255, 255]:
        // R = round((255*128 + 255*127)/255) = 255
        // G = round((0*128 + 255*127)/255) = 127
        // B = round((0*128 + 255*127)/255) = 127
        assert_eq!(
            composite_straight_alpha_pixel([255, 0, 0, 128], [255, 255, 255]),
            [255, 127, 127]
        );
        // 50% alpha (128/255) white over saturated green [0, 255, 0]:
        // R = round((255*128 + 0*127)/255) = 128
        // G = round((255*128 + 255*127)/255) = 255
        // B = round((255*128 + 0*127)/255) = 128
        assert_eq!(
            composite_straight_alpha_pixel([255, 255, 255, 128], [0, 255, 0]),
            [128, 255, 128]
        );
    }

    #[test]
    fn format_and_background_validation_rejects_invalid_combinations() {
        let jpeg_transparent = ExportOptions {
            format: ExportFormat::Jpeg,
            background: ExportBackground::Transparent,
            ..Default::default()
        };
        let err = jpeg_transparent.validate().unwrap_err();
        assert!(err
            .to_string()
            .contains("JPEG does not support transparent"));

        let bad_quality = ExportOptions {
            format: ExportFormat::Jpeg,
            background: ExportBackground::SolidRgb([255, 255, 255]),
            jpeg_quality: 0,
            ..Default::default()
        };
        assert!(bad_quality.validate().is_err());

        let lossy_webp = ExportOptions {
            format: ExportFormat::WebP,
            webp_lossless: false,
            ..Default::default()
        };
        assert!(lossy_webp.validate().is_err());

        let bad_pad = ExportOptions {
            crop: Some(CropOptions {
                padding_percent: -5.0,
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(bad_pad.validate().is_err());

        let valid_jpeg = ExportOptions {
            format: ExportFormat::Jpeg,
            background: ExportBackground::SolidRgb([255, 255, 255]),
            jpeg_quality: 85,
            ..Default::default()
        };
        assert!(valid_jpeg.validate().is_ok());
    }

    #[test]
    fn encodes_png_jpeg_and_lossless_webp_without_exif_or_icc() {
        let img = make_synthetic_subject(16, 12, (3, 2, 12, 9), 255);

        // PNG default
        let mut png_bytes = Vec::new();
        let dims =
            export_image_to_writer(&img, Cursor::new(&mut png_bytes), &ExportOptions::default())
                .unwrap();
        assert_eq!(dims, (16, 12));
        assert!(png_bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]));
        // No iCCP or eXIf chunk headers
        assert!(!png_bytes.windows(4).any(|w| w == b"iCCP" || w == b"eXIf"));

        // JPEG solid white + crop
        let mut jpg_bytes = Vec::new();
        let jpg_opts = ExportOptions {
            format: ExportFormat::Jpeg,
            background: ExportBackground::SolidRgb([255, 255, 255]),
            crop: Some(CropOptions {
                padding_percent: 0.0,
                alpha_threshold: DEFAULT_CROP_ALPHA_THRESHOLD,
                square: false,
            }),
            jpeg_quality: 90,
            webp_lossless: true,
        };
        let dims = export_image_to_writer(&img, Cursor::new(&mut jpg_bytes), &jpg_opts).unwrap();
        assert_eq!(dims, (10, 8));
        assert_eq!(&jpg_bytes[0..2], &[0xFF, 0xD8]);
        assert!(!jpg_bytes.windows(11).any(|w| w == b"ICC_PROFILE"));
        assert!(!jpg_bytes.windows(4).any(|w| w == b"Exif"));

        // WebP lossless transparent
        let mut webp_bytes = Vec::new();
        let webp_opts = ExportOptions {
            format: ExportFormat::WebP,
            background: ExportBackground::Transparent,
            ..Default::default()
        };
        let dims = export_image_to_writer(&img, Cursor::new(&mut webp_bytes), &webp_opts).unwrap();
        assert_eq!(dims, (16, 12));
        assert_eq!(&webp_bytes[0..4], b"RIFF");
        assert_eq!(&webp_bytes[8..12], b"WEBP");
        // Verify pixel-exact lossless round-trip
        let decoded = image::load_from_memory(&webp_bytes).unwrap().to_rgba8();
        assert_eq!(decoded, img);
    }

    #[test]
    fn format_output_filename_follows_collision_and_format_rules() {
        assert_eq!(
            format_output_filename("photo", "jpg", false, ExportFormat::Png),
            "photo.png"
        );
        assert_eq!(
            format_output_filename("photo", "jpg", true, ExportFormat::Png),
            "photo_jpg.png"
        );
        assert_eq!(
            format_output_filename("photo", "JPG", true, ExportFormat::Jpeg),
            "photo_jpg.jpg"
        );
        assert_eq!(
            format_output_filename("photo", "png", false, ExportFormat::WebP),
            "photo.webp"
        );
    }

    #[test]
    fn same_file_check_catches_jpg_overwrite() {
        let dir =
            std::env::temp_dir().join(format!("rustmatte_export_same_file_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("photo.jpg");
        fs::write(&input, b"dummy").unwrap();

        assert!(paths_refer_to_same_file(&input, &dir.join("photo.jpg")));
        assert!(!paths_refer_to_same_file(&input, &dir.join("photo.png")));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "requires local ONNX model weights and tests/fixtures/produk1.jpg"]
    fn real_model_export_smoke_test() {
        let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/produk1.jpg");
        let mut remover = crate::Remover::new(crate::Config::default()).unwrap();
        let output = remover.process(&fixture).unwrap();
        let mut jpg = Vec::new();
        let opts = ExportOptions {
            format: ExportFormat::Jpeg,
            background: ExportBackground::SolidRgb([255, 255, 255]),
            crop: Some(CropOptions {
                padding_percent: 10.0,
                alpha_threshold: DEFAULT_CROP_ALPHA_THRESHOLD,
                square: true,
            }),
            jpeg_quality: 90,
            webp_lossless: true,
        };
        let (w, h) = export_image_to_writer(&output.image, Cursor::new(&mut jpg), &opts).unwrap();
        assert_eq!(w, h);
        assert!(w > 0);
        assert_eq!(&jpg[0..2], &[0xFF, 0xD8]);
    }
}
