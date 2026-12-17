//! RustMatte CLI - Command line interface for offline background removal.

mod batch;

use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use clap::{Parser, Subcommand, ValueEnum};
use rustmatte_core::decode::Warning;
use rustmatte_core::model::{
    check_model_status_with_custom, default_cache_dir, delete_cached_model, spec_for_tier,
    ModelSpec, ModelStatus,
};
use rustmatte_core::session::default_thread_count;
use rustmatte_core::{
    download_model, export_image_to_path, extract_source_host, manifest_entry_for_tier,
    partial_download_info, paths_refer_to_same_file, Config, CropOptions, ExecutionProvider,
    ExportBackground, ExportFormat, ExportOptions, ModelTier, RefineConfig, Remover, StageTimings,
    DEFAULT_CROP_ALPHA_THRESHOLD, DEFAULT_JPEG_QUALITY,
};

/// Model processing tier for CLI selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliTier {
    /// Balanced/Quality tier using BiRefNet Lite 512 (default).
    #[value(alias = "balanced")]
    Quality,
    /// Fast tier using U-2-Netp: best for people and products on clean backgrounds; may leave smears on fur or textured backgrounds.
    Fast,
    /// Maximum quality tier using BEN2 Base FP32 (1024x1024; slower on CPU, higher RAM).
    /// Hidden from help until its download source is public and hash-verified; the code path
    /// stays available for `--model-path` testing.
    #[value(alias = "ben2", hide = true)]
    Maximum,
}

impl From<CliTier> for ModelTier {
    fn from(tier: CliTier) -> Self {
        match tier {
            CliTier::Quality => ModelTier::Quality,
            CliTier::Fast => ModelTier::Fast,
            CliTier::Maximum => ModelTier::Maximum,
        }
    }
}

/// Edge refinement level for CLI selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliRefine {
    /// Disable guided filter and color defringing (raw mask).
    None,
    /// Guided filter edge alignment only (no color defringing).
    Light,
    /// Guided filter edge alignment and 5x5 boundary color defringing (default per D-021).
    Standard,
}

/// Execution provider / hardware device for CLI selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliDevice {
    /// Pure CPU inference with multi-threaded intra-op parallelism (default).
    Cpu,
    /// DirectML hardware acceleration for DirectX 12 GPUs on Windows.
    Directml,
    /// CoreML hardware acceleration for Apple Silicon / Neural Engine on macOS.
    Coreml,
    /// Automatically selects hardware acceleration with graceful CPU fallback.
    Auto,
}

impl From<CliDevice> for ExecutionProvider {
    fn from(device: CliDevice) -> Self {
        match device {
            CliDevice::Cpu => ExecutionProvider::Cpu,
            CliDevice::Directml => ExecutionProvider::DirectML,
            CliDevice::Coreml => ExecutionProvider::CoreML,
            CliDevice::Auto => ExecutionProvider::Auto,
        }
    }
}

/// Output image format for CLI selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliFormat {
    /// Lossless PNG (default; supports transparency).
    Png,
    /// Lossy JPEG (requires a solid --background color; supports --quality 1..100).
    #[value(alias = "jpg")]
    Jpeg,
    /// Lossless WebP (VP8L; supports transparency).
    Webp,
}

impl From<CliFormat> for ExportFormat {
    fn from(fmt: CliFormat) -> Self {
        match fmt {
            CliFormat::Png => ExportFormat::Png,
            CliFormat::Jpeg => ExportFormat::Jpeg,
            CliFormat::Webp => ExportFormat::WebP,
        }
    }
}

/// Command-line argument specifications for RustMatte.
#[derive(Parser, Debug)]
#[command(
    name = "rustmatte",
    about = "Offline, privacy-first AI background remover with a Rust core",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Input image file or directory containing images (JPEG, PNG, WebP, BMP)
    #[arg(value_name = "INPUT")]
    input: Option<PathBuf>,

    /// Output destination: image file path for file input, or directory for batch input (alias: --out)
    #[arg(short = 'o', long = "output", alias = "out")]
    output: Option<PathBuf>,

    /// Output format: png (default), jpeg, or webp (lossless)
    #[arg(long = "format", default_value = "png")]
    format: CliFormat,

    /// Output background: transparent (default) or a hex color such as #ffffff
    #[arg(long = "background", default_value = "transparent")]
    background: String,

    /// Crop output tightly to the foreground subject bounding box
    #[arg(long = "crop")]
    crop: bool,

    /// Padding around cropped subject as a percentage of its longer side (0..100; requires --crop)
    #[arg(long = "padding")]
    padding: Option<f32>,

    /// Extend the shorter side of the cropped output with background color to form a square canvas (requires --crop)
    #[arg(long = "square")]
    square: bool,

    /// JPEG encoder quality from 1 to 100 (default: 90; JPEG only)
    #[arg(long = "quality")]
    quality: Option<u8>,

    /// Recursively scan subdirectories for images when processing a directory (default: off)
    #[arg(short = 'r', long = "recursive")]
    recursive: bool,

    /// Skip processing if the target output file already exists (batch mode)
    #[arg(long = "skip-existing")]
    skip_existing: bool,

    /// Downscale image so that its longest side is at most N pixels, preserving aspect ratio (default: off)
    #[arg(long = "max-side")]
    max_side: Option<u32>,

    /// Edge refinement level: none, light, or standard (default: standard)
    #[arg(long = "refine", default_value = "standard")]
    refine: CliRefine,

    /// Disable postprocessing edge refinement (alias for --refine none)
    #[arg(long = "no-refine")]
    no_refine: bool,

    /// Model tier: quality (default) or fast (best for people and products on clean backgrounds; may leave smears on fur or textured backgrounds)
    #[arg(short = 't', long = "tier", default_value = "quality")]
    tier: CliTier,

    /// Target hardware execution provider: cpu (default), directml, coreml, auto
    #[arg(long = "device", default_value = "cpu")]
    device: CliDevice,

    /// Custom path to ONNX model weights file. If omitted, uses standard lookup order
    #[arg(short = 'm', long = "model-path")]
    model_path: Option<PathBuf>,

    /// Number of intra-op execution threads (defaults to half of logical CPUs, clamped to 2..=8)
    #[arg(long = "threads")]
    threads: Option<usize>,

    /// Overwrite output file if it already exists
    #[arg(long = "overwrite")]
    overwrite: bool,

    /// Automatically confirm model download without interactive prompt
    #[arg(short = 'y', long = "yes")]
    yes: bool,

    /// Disable network access completely (refuses to download missing models)
    #[arg(long = "no-download")]
    no_download: bool,

    /// Print detailed timing breakdown for each pipeline stage to stderr
    #[arg(short = 'v', long = "verbose")]
    verbose: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Manage offline AI model weights (list or pre-download)
    Models(ModelsArgs),
}

#[derive(Parser, Debug)]
struct ModelsArgs {
    #[command(subcommand)]
    action: ModelsAction,
}

#[derive(Subcommand, Debug)]
enum ModelsAction {
    /// List all model profiles, local cache status, sizes, licenses, and checksum verification
    List,
    /// Download model weights to the local OS cache directory (with disk check and resume)
    Download {
        /// Model profile to download: quality/balanced (default) or fast
        #[arg(short = 't', long = "tier", default_value = "quality")]
        tier: CliTier,

        /// Automatically confirm download without interactive prompt
        #[arg(short = 'y', long = "yes")]
        yes: bool,
    },
    /// Delete a cached model (and any partial download) to free disk space
    Delete {
        /// Model profile to delete: quality/balanced or fast
        #[arg(short = 't', long = "tier")]
        tier: CliTier,

        /// Skip confirmation prompt
        #[arg(short = 'y', long = "yes")]
        yes: bool,
    },
    /// Verify SHA-256 checksum integrity of cached model weights
    Verify {
        /// Optional model profile to verify (verifies all profiles if omitted)
        #[arg(short = 't', long = "tier")]
        tier: Option<CliTier>,
    },
}

fn target_cache_dir() -> PathBuf {
    std::env::var("RUSTMATTE_MODEL_DIR")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(default_cache_dir)
}

fn prompt_user_consent(spec: &ModelSpec) -> Result<bool, String> {
    let size_mb = spec.expected_size as f64 / (1024.0 * 1024.0);
    let host = spec
        .source_urls
        .first()
        .map(|u| extract_source_host(u))
        .unwrap_or_else(|| "unknown host".to_string());

    eprintln!("\nRustMatte Offline AI Model Downloader");
    eprintln!("--------------------------------------");
    eprintln!("File:    {}", spec.default_filename);
    eprintln!("Size:    {size_mb:.1} MB");
    eprintln!("Source:  {host}");
    eprintln!("License: {}", spec.license);
    eprintln!();
    eprintln!("This is a one-time network download to obtain the model weights.");
    eprintln!("Once downloaded, all background removal operations run completely offline.");
    eprintln!("No user data, images, or telemetry will ever be transmitted.");
    eprint!("\nDownload now? [y/N]: ");
    std::io::stderr()
        .flush()
        .map_err(|e| format!("IO error: {e}"))?;

    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .map_err(|e| format!("Failed to read user input: {e}"))?;

    let trimmed = input.trim().to_ascii_lowercase();
    Ok(trimmed == "y" || trimmed == "yes")
}

fn ensure_model_available(
    spec: &'static ModelSpec,
    custom_path: Option<&Path>,
    auto_confirm: bool,
    no_download: bool,
) -> Result<PathBuf, String> {
    let status = check_model_status_with_custom(custom_path, spec.tier);

    match status {
        ModelStatus::Verified { path } => Ok(path),
        ModelStatus::Corrupt {
            path,
            expected,
            actual,
        } => Err(format!(
            "Model file '{}' is corrupt (checksum mismatch).\nExpected: {expected}\nActual:   {actual}\nPlease remove it or run 'rustmatte models download' to re-fetch a valid copy.",
            path.display()
        )),
        ModelStatus::Missing {
            expected_cache_path: _,
        } => {
            if no_download {
                return Err(format!(
                    "Model file '{}' not found and '--no-download' was specified.\nDownload it manually or run 'rustmatte models download --tier {}' without '--no-download'.",
                    spec.default_filename,
                    match spec.tier {
                        ModelTier::Quality => "quality",
                        ModelTier::Fast => "fast",
                        ModelTier::Maximum => "maximum",
                    }
                ));
            }

            if !auto_confirm {
                if !std::io::stdin().is_terminal() {
                    return Err(format!(
                        "Model file '{}' is not present in local storage.\nInteractive confirmation is required. Pass '--yes' / '-y' to allow automatic download, or run 'rustmatte models download'.",
                        spec.default_filename
                    ));
                }

                let confirmed = prompt_user_consent(spec)?;
                if !confirmed {
                    return Err("Model download declined by user. Aborting.".to_string());
                }
            }

            let cache_dir = target_cache_dir();
            eprintln!("Starting model download...");

            let mut last_reported_pct: i32 = -1;
            let downloaded_path = download_model(spec, &cache_dir, |downloaded, total| {
                let pct = if total > 0 {
                    (downloaded as f64 / total as f64 * 100.0) as i32
                } else {
                    0
                };

                if pct != last_reported_pct {
                    last_reported_pct = pct;
                    let down_mb = downloaded as f64 / (1024.0 * 1024.0);
                    let total_mb = total as f64 / (1024.0 * 1024.0);
                    eprint!(
                        "\rDownloading model: {down_mb:.1} / {total_mb:.1} MB ({pct:.1}%)",
                        pct = pct as f64
                    );
                    let _ = std::io::stderr().flush();
                }
            })
            .map_err(|e| format!("Download failed: {e}"))?;

            eprintln!(
                "\nModel verified and cached at: {}",
                downloaded_path.display()
            );
            Ok(downloaded_path)
        }
    }
}

/// Tiers shown by `rustmatte models list` and `models verify`.
/// The Maximum (BEN2) tier is `Hidden` and intentionally absent: a cached
/// `ben2_fp32.onnx` file must never make it selectable.
const LISTED_MODEL_TIERS: [ModelTier; 2] = [ModelTier::Quality, ModelTier::Fast];

fn handle_models_command(args: ModelsArgs) -> Result<(), String> {
    match args.action {
        ModelsAction::List => {
            let tiers = LISTED_MODEL_TIERS;
            let cache_dir = target_cache_dir();
            println!(
                "{:<10} {:<18} {:<24} {:<10} {:<12} Status",
                "Profile", "Engine", "File Name", "Size", "License"
            );
            println!("{}", "-".repeat(96));

            for tier in tiers {
                let spec = spec_for_tier(tier);
                let entry = manifest_entry_for_tier(tier);
                let size_mb = spec.expected_size as f64 / (1024.0 * 1024.0);
                let status_str = match check_model_status_with_custom(None, tier) {
                    ModelStatus::Verified { path } => {
                        format!("Cached (Verified: {})", path.display())
                    }
                    ModelStatus::Corrupt { path, .. } => {
                        format!("Corrupt checksum ({})", path.display())
                    }
                    ModelStatus::Missing {
                        expected_cache_path,
                    } => {
                        if let Some(partial) = partial_download_info(spec, &cache_dir) {
                            let part_mb = partial.bytes_downloaded as f64 / (1024.0 * 1024.0);
                            format!(
                                "Partial ({part_mb:.1} / {size_mb:.1} MB resumable in {})",
                                partial.part_path.display()
                            )
                        } else {
                            format!("Not cached (expected: {})", expected_cache_path.display())
                        }
                    }
                };

                println!(
                    "{:<10} {:<18} {:<24} {:<10} {:<12} {}",
                    entry.id,
                    entry.engine,
                    spec.default_filename,
                    format!("{size_mb:.1} MB"),
                    spec.license,
                    status_str
                );
            }
            Ok(())
        }
        ModelsAction::Download { tier, yes } => {
            let model_tier = resolve_visible_model_tier(tier)?;
            let spec = spec_for_tier(model_tier);
            ensure_model_available(spec, None, yes, false)?;
            Ok(())
        }
        ModelsAction::Delete { tier, yes } => {
            let model_tier = resolve_visible_model_tier(tier)?;
            let entry = manifest_entry_for_tier(model_tier);
            let spec = spec_for_tier(model_tier);
            if !yes {
                if !std::io::stdin().is_terminal() {
                    return Err(format!(
                        "Pass '--yes' / '-y' to delete '{}' non-interactively.",
                        spec.default_filename
                    ));
                }
                eprint!(
                    "Delete cached model '{}' ({})? [y/N]: ",
                    entry.id, spec.default_filename
                );
                std::io::stderr()
                    .flush()
                    .map_err(|e| format!("IO error: {e}"))?;
                let mut input = String::new();
                std::io::stdin()
                    .read_line(&mut input)
                    .map_err(|e| format!("Failed to read user input: {e}"))?;
                let trimmed = input.trim().to_ascii_lowercase();
                if trimmed != "y" && trimmed != "yes" {
                    return Err("Model deletion cancelled by user.".to_string());
                }
            }
            match delete_cached_model(model_tier).map_err(|e| format!("Delete failed: {e}"))? {
                Some((path, freed)) => {
                    let freed_mb = freed as f64 / (1024.0 * 1024.0);
                    println!("Deleted {} (freed {freed_mb:.2} MB).", path.display());
                    Ok(())
                }
                None => {
                    println!(
                        "Model '{}' ({}) is not present in local cache.",
                        entry.id, spec.default_filename
                    );
                    Ok(())
                }
            }
        }
        ModelsAction::Verify { tier } => {
            let tiers: Vec<ModelTier> = match tier {
                Some(t) => vec![resolve_visible_model_tier(t)?],
                None => LISTED_MODEL_TIERS.to_vec(),
            };
            let mut any_failed = false;
            for t in tiers {
                let entry = manifest_entry_for_tier(t);
                match check_model_status_with_custom(None, t) {
                    ModelStatus::Verified { path } => {
                        println!("[ok] {} ({}): {}", entry.id, entry.engine, path.display());
                    }
                    ModelStatus::Corrupt {
                        path,
                        expected,
                        actual,
                    } => {
                        eprintln!(
                            "[corrupt] {} ({}): {}\n  expected={expected}\n  actual=  {actual}",
                            entry.id,
                            entry.engine,
                            path.display()
                        );
                        any_failed = true;
                    }
                    ModelStatus::Missing {
                        expected_cache_path,
                    } => {
                        eprintln!(
                            "[missing] {} ({}): not found (expected {})",
                            entry.id,
                            entry.engine,
                            expected_cache_path.display()
                        );
                        any_failed = true;
                    }
                }
            }
            if any_failed {
                Err("One or more requested models failed verification or are missing.".to_string())
            } else {
                Ok(())
            }
        }
    }
}

fn is_same_file(path_a: &Path, path_b: &Path) -> bool {
    paths_refer_to_same_file(path_a, path_b)
}

fn build_export_options(cli: &Cli) -> Result<ExportOptions, String> {
    let format: ExportFormat = cli.format.into();
    let background = ExportBackground::parse_str(&cli.background).map_err(|e| e.to_string())?;

    if !cli.crop && cli.padding.is_some() {
        return Err("Option '--padding' requires '--crop'.".to_string());
    }
    if !cli.crop && cli.square {
        return Err("Option '--square' requires '--crop'.".to_string());
    }

    if let Some(q) = cli.quality {
        match format {
            ExportFormat::Png => {
                return Err(
                    "Option '--quality' applies to JPEG only; PNG output is always lossless."
                        .to_string(),
                );
            }
            ExportFormat::WebP => {
                return Err(
                    "Option '--quality' applies to JPEG only; built-in WebP output is lossless-only."
                        .to_string(),
                );
            }
            ExportFormat::Jpeg => {
                if q == 0 || q > 100 {
                    return Err(format!(
                        "Option '--quality {q}' is out of range. Expected a value between 1 and 100."
                    ));
                }
            }
        }
    }

    let crop = if cli.crop {
        Some(CropOptions {
            padding_percent: cli.padding.unwrap_or(0.0),
            alpha_threshold: DEFAULT_CROP_ALPHA_THRESHOLD,
            square: cli.square,
        })
    } else {
        None
    };

    let options = ExportOptions {
        format,
        background,
        crop,
        jpeg_quality: cli.quality.unwrap_or(DEFAULT_JPEG_QUALITY),
        webp_lossless: true,
    };
    options.validate().map_err(|e| e.to_string())?;
    Ok(options)
}

fn get_refine_config(cli: &Cli) -> RefineConfig {
    if cli.no_refine || cli.refine == CliRefine::None {
        RefineConfig {
            enable_guided_filter: false,
            enable_defringing: false,
            ..RefineConfig::default()
        }
    } else if cli.refine == CliRefine::Light {
        RefineConfig {
            enable_guided_filter: true,
            enable_defringing: false,
            ..RefineConfig::default()
        }
    } else {
        RefineConfig::default()
    }
}

/// When `custom_path` is absent, hidden tiers like Maximum are refused in the normal
/// inference path. A verified local file passed via `--model-path` remains allowed.
fn ensure_inference_tier_allowed(tier: &CliTier, custom_path: Option<&Path>) -> Result<(), String> {
    if *tier == CliTier::Maximum && custom_path.is_none() {
        return Err(
            "Maximum tier is hidden: pass a verified local ONNX file via '--model-path' or choose 'quality'/'fast'."
                .to_string(),
        );
    }
    Ok(())
}

/// Maps a CLI tier to its manifest tier for the `models` management subcommands.
///
/// The Maximum (BEN2) tier is `Hidden` in the manifest, so it is refused here with a
/// friendly message instead of being listed, downloaded, verified, or deleted.
fn resolve_visible_model_tier(tier: CliTier) -> Result<ModelTier, String> {
    match tier {
        CliTier::Quality => Ok(ModelTier::Quality),
        CliTier::Fast => Ok(ModelTier::Fast),
        CliTier::Maximum => Err(
            "The Maximum tier is hidden and not yet available for public release: it cannot be listed, downloaded, verified, or deleted until its source is public and hash-verified."
                .to_string(),
        ),
    }
}

fn run_single(cli: &Cli, input_path: &Path, output_path: &Path) -> Result<(), String> {
    ensure_inference_tier_allowed(&cli.tier, cli.model_path.as_deref())?;
    let export_options = build_export_options(cli)?;

    if is_same_file(input_path, output_path) {
        return Err(format!(
            "Output path '{}' cannot be identical to input file.",
            output_path.display()
        ));
    }

    if output_path.exists() && !cli.overwrite {
        return Err(format!(
            "Output file '{}' already exists. Pass '--overwrite' to allow replacing it.",
            output_path.display()
        ));
    }

    let tier: ModelTier = cli.tier.into();
    let spec = spec_for_tier(tier);
    let resolved_model_path =
        ensure_model_available(spec, cli.model_path.as_deref(), cli.yes, cli.no_download)?;

    let thread_count = cli.threads.unwrap_or_else(default_thread_count);
    let config = Config {
        tier,
        model_path: Some(resolved_model_path),
        threads: thread_count,
        refine: get_refine_config(cli),
        execution_provider: cli.device.into(),
    };

    let mut remover = Remover::new(config).map_err(|e| e.to_string())?;

    let output = remover
        .process_with_options(input_path, cli.max_side)
        .map_err(|e| e.to_string())?;

    for warning in &output.warnings {
        match warning {
            Warning::DamagedInput(msg) => {
                eprintln!("Warning: {msg}");
            }
        }
    }

    let t_write = Instant::now();
    export_image_to_path(&output.image, output_path, &export_options, cli.overwrite)
        .map_err(|e| e.to_string())?;
    let write_ms = t_write.elapsed().as_secs_f64() * 1000.0;

    if cli.verbose {
        let StageTimings {
            model_load_ms,
            decode_ms,
            preprocess_ms,
            inference_ms,
            postprocess_ms,
        } = output.timings;

        let total_ms =
            model_load_ms + decode_ms + preprocess_ms + inference_ms + postprocess_ms + write_ms;

        eprintln!(
            "\nExecution Timing Breakdown (Active device: {}):",
            remover.execution_provider()
        );
        eprintln!("  [timing] Model load:  {:>8.2} ms", model_load_ms);
        eprintln!("  [timing] Decode:      {:>8.2} ms", decode_ms);
        eprintln!("  [timing] Preprocess:  {:>8.2} ms", preprocess_ms);
        eprintln!("  [timing] Inference:   {:>8.2} ms", inference_ms);
        eprintln!("  [timing] Postprocess: {:>8.2} ms", postprocess_ms);
        eprintln!("  [timing] Write:       {:>8.2} ms", write_ms);
        eprintln!("  --------------------------------");
        eprintln!("  [timing] Total:       {:>8.2} ms", total_ms);
    }

    Ok(())
}

fn run_batch(cli: &Cli, input_dir: &Path, output_dir: &Path) -> Result<ExitCode, String> {
    ensure_inference_tier_allowed(&cli.tier, cli.model_path.as_deref())?;
    let export_options = build_export_options(cli)?;

    let (jobs, discovery_warnings) =
        batch::discover_batch_jobs(input_dir, output_dir, cli.recursive, export_options.format)?;

    for warning in discovery_warnings {
        eprintln!("Warning: {warning}");
    }

    let total = jobs.len();
    if total == 0 {
        return Err(format!(
            "No supported image files found in '{}'",
            input_dir.display()
        ));
    }

    let tier: ModelTier = cli.tier.into();
    let spec = spec_for_tier(tier);
    let resolved_model_path =
        ensure_model_available(spec, cli.model_path.as_deref(), cli.yes, cli.no_download)?;

    let thread_count = cli.threads.unwrap_or_else(default_thread_count);
    let config = Config {
        tier,
        model_path: Some(resolved_model_path),
        threads: thread_count,
        refine: get_refine_config(cli),
        execution_provider: cli.device.into(),
    };

    let mut remover = Remover::new(config).map_err(|e| e.to_string())?;

    let mut processed: usize = 0;
    let mut skipped: usize = 0;
    let mut failed: usize = 0;
    let mut total_warnings: usize = 0;
    let mut total_image_duration = std::time::Duration::ZERO;
    let batch_start = Instant::now();

    for (idx, job) in jobs.iter().enumerate() {
        let step = idx + 1;

        if is_same_file(&job.input_path, &job.output_path) {
            eprintln!(
                "[{step}/{total}] {}: failed (refusing to write output on top of input file)",
                job.display_name
            );
            failed += 1;
            continue;
        }

        if job.output_path.exists() {
            if cli.skip_existing {
                eprintln!(
                    "[{step}/{total}] {}: skipped (already exists)",
                    job.display_name
                );
                skipped += 1;
                continue;
            }
            if !cli.overwrite {
                eprintln!(
                    "[{step}/{total}] {}: failed (destination exists, use --overwrite or --skip-existing)",
                    job.display_name
                );
                failed += 1;
                continue;
            }
        }

        let t_img = Instant::now();
        match remover.process_with_options(&job.input_path, cli.max_side) {
            Ok(output) => {
                if let Err(e) = export_image_to_path(
                    &output.image,
                    &job.output_path,
                    &export_options,
                    cli.overwrite,
                ) {
                    eprintln!(
                        "[{step}/{total}] {}: failed (save error: {e})",
                        job.display_name
                    );
                    failed += 1;
                    continue;
                }

                let elapsed = t_img.elapsed();
                let elapsed_ms = elapsed.as_millis();
                total_image_duration += elapsed;
                processed += 1;

                let warn_count = output.warnings.len();
                total_warnings += warn_count;

                if warn_count > 0 {
                    let warn_msgs: Vec<String> = output
                        .warnings
                        .into_iter()
                        .map(|w| match w {
                            Warning::DamagedInput(m) => m,
                        })
                        .collect();
                    eprintln!(
                        "[{step}/{total}] {}: ok with warning ({}) ({}ms)",
                        job.display_name,
                        warn_msgs.join("; "),
                        elapsed_ms
                    );
                } else {
                    eprintln!(
                        "[{step}/{total}] {}: ok ({}ms)",
                        job.display_name, elapsed_ms
                    );
                }
            }
            Err(e) => {
                eprintln!("[{step}/{total}] {}: failed ({e})", job.display_name);
                failed += 1;
            }
        }
    }

    let total_batch_secs = batch_start.elapsed().as_secs_f64();
    let avg_ms = if processed > 0 {
        (total_image_duration.as_secs_f64() * 1000.0) / (processed as f64)
    } else {
        0.0
    };

    eprintln!("\nBatch Summary:");
    eprintln!("  Device:       {}", remover.execution_provider());
    eprintln!("  Processed:    {processed}");
    eprintln!("  Skipped:      {skipped}");
    eprintln!("  Failed:       {failed}");
    eprintln!("  Warnings:     {total_warnings}");
    eprintln!("  Total time:   {total_batch_secs:.2}s");
    eprintln!("  Average time: {avg_ms:.1}ms / image (excluding model load)");

    if failed > 0 && (processed > 0 || skipped > 0) {
        Ok(ExitCode::from(2))
    } else if failed > 0 && processed == 0 && skipped == 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_app(cli: Cli) -> Result<ExitCode, String> {
    if let Some(Commands::Models(models_args)) = cli.command {
        handle_models_command(models_args)?;
        return Ok(ExitCode::SUCCESS);
    }

    let input = match &cli.input {
        Some(p) => p,
        None => {
            return Err(
                "Missing required argument <INPUT>. Run 'rustmatte --help' for usage instructions."
                    .to_string(),
            );
        }
    };

    if !input.exists() {
        return Err(format!("Input path '{}' does not exist", input.display()));
    }

    if input.is_dir() {
        let output_dir = cli
            .output
            .clone()
            .unwrap_or_else(|| batch::default_batch_output_dir(input));
        run_batch(&cli, input, &output_dir)
    } else {
        let output_path = match &cli.output {
            Some(p) => p.clone(),
            None => {
                return Err(
                    "Missing required option '-o, --output <OUTPUT>' for single file input. Run 'rustmatte --help' for usage instructions."
                        .to_string(),
                );
            }
        };
        run_single(&cli, input, &output_path)?;
        Ok(ExitCode::SUCCESS)
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match run_app(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_cli_device_parsing() {
        let args = Cli::parse_from(["rustmatte", "input.jpg", "-o", "out.png"]);
        assert_eq!(args.device, CliDevice::Cpu);

        let args = Cli::parse_from([
            "rustmatte",
            "input.jpg",
            "-o",
            "out.png",
            "--device",
            "directml",
        ]);
        assert_eq!(args.device, CliDevice::Directml);

        let args = Cli::parse_from([
            "rustmatte",
            "input.jpg",
            "-o",
            "out.png",
            "--device",
            "coreml",
        ]);
        assert_eq!(args.device, CliDevice::Coreml);

        let args = Cli::parse_from([
            "rustmatte",
            "input.jpg",
            "-o",
            "out.png",
            "--device",
            "auto",
        ]);
        assert_eq!(args.device, CliDevice::Auto);
    }

    #[test]
    fn test_cli_models_subcommands_parsing() {
        let list_cmd = Cli::parse_from(["rustmatte", "models", "list"]);
        assert!(matches!(
            list_cmd.command,
            Some(Commands::Models(ModelsArgs {
                action: ModelsAction::List
            }))
        ));

        let dl_cmd = Cli::parse_from([
            "rustmatte",
            "models",
            "download",
            "--tier",
            "balanced",
            "--yes",
        ]);
        assert!(matches!(
            dl_cmd.command,
            Some(Commands::Models(ModelsArgs {
                action: ModelsAction::Download {
                    tier: CliTier::Quality,
                    yes: true
                }
            }))
        ));

        let del_cmd = Cli::parse_from(["rustmatte", "models", "delete", "--tier", "fast", "-y"]);
        assert!(matches!(
            del_cmd.command,
            Some(Commands::Models(ModelsArgs {
                action: ModelsAction::Delete {
                    tier: CliTier::Fast,
                    yes: true
                }
            }))
        ));

        let ver_cmd = Cli::parse_from(["rustmatte", "models", "verify"]);
        assert!(matches!(
            ver_cmd.command,
            Some(Commands::Models(ModelsArgs {
                action: ModelsAction::Verify { tier: None }
            }))
        ));
    }

    #[test]
    fn test_maximum_tier_blocked_in_normal_inference_path() {
        let err = ensure_inference_tier_allowed(&CliTier::Maximum, None);
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("hidden"));

        let ok = ensure_inference_tier_allowed(&CliTier::Quality, None);
        assert!(ok.is_ok());

        let explicit_ok = ensure_inference_tier_allowed(
            &CliTier::Maximum,
            Some(std::path::Path::new("./custom.onnx")),
        );
        assert!(explicit_ok.is_ok());
    }

    #[test]
    fn test_maximum_tier_refused_in_download_subcommand() {
        let args = ModelsArgs {
            action: ModelsAction::Download {
                tier: CliTier::Maximum,
                yes: true,
            },
        };
        let result = handle_models_command(args);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not yet available"));
    }

    #[test]
    fn test_maximum_tier_refused_in_verify_subcommand() {
        let args = ModelsArgs {
            action: ModelsAction::Verify {
                tier: Some(CliTier::Maximum),
            },
        };
        let result = handle_models_command(args);
        assert!(result.is_err());
        let msg = result.unwrap_err();
        assert!(msg.contains("hidden"), "unexpected message: {msg}");
        assert!(
            msg.contains("not yet available"),
            "unexpected message: {msg}"
        );
    }

    #[test]
    fn test_maximum_tier_refused_in_delete_subcommand() {
        let args = ModelsArgs {
            action: ModelsAction::Delete {
                tier: CliTier::Maximum,
                yes: true,
            },
        };
        let result = handle_models_command(args);
        assert!(result.is_err());
        let msg = result.unwrap_err();
        assert!(msg.contains("hidden"), "unexpected message: {msg}");
        assert!(
            msg.contains("not yet available"),
            "unexpected message: {msg}"
        );
    }

    #[test]
    fn test_visible_tiers_resolve_for_management_subcommands() {
        assert_eq!(
            resolve_visible_model_tier(CliTier::Quality).unwrap(),
            ModelTier::Quality
        );
        assert_eq!(
            resolve_visible_model_tier(CliTier::Fast).unwrap(),
            ModelTier::Fast
        );
        assert!(resolve_visible_model_tier(CliTier::Maximum).is_err());
    }

    #[test]
    fn test_listed_tiers_never_include_hidden_maximum() {
        assert_eq!(LISTED_MODEL_TIERS, [ModelTier::Quality, ModelTier::Fast]);
        assert!(!LISTED_MODEL_TIERS.contains(&ModelTier::Maximum));
    }

    #[test]
    fn test_cached_ben2_file_does_not_make_maximum_selectable() {
        // Guards depend on tier identity, not on cache contents: a BEN2 file sitting in
        // the cache directory must still be refused in the normal inference path.
        let guard = ensure_inference_tier_allowed(&CliTier::Maximum, None);
        assert!(guard.is_err());
        assert!(resolve_visible_model_tier(CliTier::Maximum).is_err());
        // The same tier is only reachable with an explicit, user-supplied model path.
        assert!(ensure_inference_tier_allowed(
            &CliTier::Maximum,
            Some(std::path::Path::new("./ben2_fp32.onnx"))
        )
        .is_ok());
    }

    #[test]
    fn test_export_options_parsing_and_validation() {
        // Default reproduces transparent PNG without crop.
        let default_cli = Cli::parse_from(["rustmatte", "in.jpg", "-o", "out.png"]);
        let opts = build_export_options(&default_cli).unwrap();
        assert!(opts.is_default_transparent_png());
        assert_eq!(opts, ExportOptions::default());

        // JPEG + transparent is rejected with a friendly error.
        let jpeg_trans = Cli::parse_from([
            "rustmatte",
            "in.jpg",
            "-o",
            "out.jpg",
            "--format",
            "jpeg",
            "--background",
            "transparent",
        ]);
        let err = build_export_options(&jpeg_trans).unwrap_err();
        assert!(err.contains("JPEG does not support transparent"));

        // JPEG + white + crop + padding + square + quality parses cleanly.
        let full_jpeg = Cli::parse_from([
            "rustmatte",
            "in.jpg",
            "-o",
            "out.jpg",
            "--format",
            "jpeg",
            "--background",
            "#ffffff",
            "--crop",
            "--padding",
            "10",
            "--square",
            "--quality",
            "85",
        ]);
        let opts = build_export_options(&full_jpeg).unwrap();
        assert_eq!(opts.format, ExportFormat::Jpeg);
        assert_eq!(opts.background, ExportBackground::SolidRgb([255, 255, 255]));
        assert_eq!(opts.jpeg_quality, 85);
        let crop = opts.crop.unwrap();
        assert!((crop.padding_percent - 10.0).abs() < 1e-6);
        assert!(crop.square);

        // --padding / --square without --crop are rejected.
        let pad_no_crop =
            Cli::parse_from(["rustmatte", "in.jpg", "-o", "out.png", "--padding", "5"]);
        assert!(build_export_options(&pad_no_crop)
            .unwrap_err()
            .contains("--crop"));

        let sq_no_crop = Cli::parse_from(["rustmatte", "in.jpg", "-o", "out.png", "--square"]);
        assert!(build_export_options(&sq_no_crop)
            .unwrap_err()
            .contains("--crop"));

        // --quality with webp is rejected honestly (lossless-only).
        let webp_q = Cli::parse_from([
            "rustmatte",
            "in.jpg",
            "-o",
            "out.webp",
            "--format",
            "webp",
            "--quality",
            "80",
        ]);
        assert!(build_export_options(&webp_q)
            .unwrap_err()
            .contains("lossless-only"));
    }

    #[test]
    fn test_cli_refuses_to_overwrite_input_jpg() {
        let temp_dir =
            std::env::temp_dir().join(format!("rustmatte_cli_overwrite_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let photo = temp_dir.join("photo.jpg");
        std::fs::write(&photo, b"original_jpg").unwrap();

        let cli = Cli::parse_from([
            "rustmatte",
            photo.to_str().unwrap(),
            "-o",
            photo.to_str().unwrap(),
            "--format",
            "jpeg",
            "--background",
            "#ffffff",
            "--overwrite",
        ]);
        let err = run_single(&cli, &photo, &photo).unwrap_err();
        assert!(err.contains("cannot be identical to input file"));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
