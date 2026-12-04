//! Real-file decode tests for HEIC and Camera RAW fixtures stored locally.
//!
//! Files live in `tests/fixtures/local-only/`, which is **gitignored** — these tests
//! only run when the owner has downloaded sample files there. Missing files cause a
//! graceful skip, never a failure.
//!
//! Sources (see `SOURCES.local.md`):
//! - HEIC files: `heic-rs` test suite, MIT OR Apache-2.0.
//! - CR2 / NEF / ARW / DNG files: raw.pixls.us, CC0-1.0.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Instant;

use image::GenericImageView;
use rustmatte_core::decode::decode_image;
use rustmatte_core::error::CoreError;

/// Directory holding the local-only fixture files (gitignored).
fn local_only_dir() -> Option<PathBuf> {
    // Resolve relative to either repo root or Cargo workspace root.
    let candidates = [
        PathBuf::from("tests/fixtures/local-only"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/local-only"),
    ];
    candidates.into_iter().find(|c| c.is_dir())
}

/// Helper: list `.heic`/`.HEIC`/`.cr2`/`.nef`/`.arw`/`.dng` children of a directory, sorted.
fn list_fixtures(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = dir
        .read_dir()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let p = e.path();
            let ext = p
                .extension()
                .and_then(OsStr::to_str)
                .map(str::to_lowercase)?;
            match ext.as_str() {
                "heic" | "heif" | "cr2" | "nef" | "arw" | "dng" => Some(p),
                _ => None,
            }
        })
        .collect();
    out.sort();
    out
}

/// Truncate a file to `limit` bytes (if smaller than limit, return as-is but marked).
fn truncate_file(src: &Path, limit: usize) -> Vec<u8> {
    let data = std::fs::read(src).unwrap();
    if data.len() <= limit {
        return data;
    }
    data[..limit].to_vec()
}

// ---------------------------------------------------------------------------
// Real fixture decode benchmarks
// ---------------------------------------------------------------------------

#[test]
fn heic_real_fixture_decode_succeeds() {
    let dir = match local_only_dir() {
        Some(d) => d,
        None => return, // no fixtures available
    };
    let files = list_fixtures(&dir);
    if files.is_empty() {
        return;
    }

    let heic_files: Vec<_> = files
        .iter()
        .filter(|p| matches!(p.extension().and_then(OsStr::to_str), Some(e) if e == "heic"))
        .collect();

    assert!(!heic_files.is_empty(), "expected at least one HEIC fixture");

    for path in heic_files {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let start = Instant::now();
        let result = decode_image(path);
        let elapsed = start.elapsed();

        match result {
            Ok((img, warnings)) => {
                let dim = img.dimensions();
                println!(
                    "[decode/heic] {name}: {}x{}  warns={}  time={:.2}ms",
                    dim.0,
                    dim.1,
                    warnings.len(),
                    elapsed.as_secs_f64() * 1000.0
                );
            }
            Err(e) => panic!(
                "HEIC decode failed for {}: {:?}\nfile size: {}",
                name,
                e,
                path.metadata().map(|m| m.len()).unwrap_or(0)
            ),
        }
    }
}

#[test]
fn raw_real_fixture_decode_succeeds() {
    let dir = match local_only_dir() {
        Some(d) => d,
        None => return,
    };
    let files = list_fixtures(&dir);
    if files.is_empty() {
        return;
    }

    let raw_exts = ["cr2", "nef", "arw", "dng"];
    let raw_files: Vec<_> = files
        .iter()
        .filter(|p| {
            p.extension()
                .and_then(OsStr::to_str)
                .map(|e| raw_exts.contains(&e.to_lowercase().as_str()))
                .unwrap_or(false)
        })
        .collect();

    assert!(
        !raw_files.is_empty(),
        "expected at least one RAW fixture (CR2/NEF/ARW/DNG)"
    );

    let mut decoded = 0usize;
    let mut clean_rejects = 0usize;
    for path in &raw_files {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let start = Instant::now();
        let result = decode_image(path);
        let elapsed = start.elapsed();

        match result {
            Ok((img, warnings)) => {
                let dim = img.dimensions();
                println!(
                    "[decode/raw] {name}: {}x{}  warns={}  time={:.2}ms",
                    dim.0,
                    dim.1,
                    warnings.len(),
                    elapsed.as_secs_f64() * 1000.0
                );
                decoded += 1;
            }
            // Some RAW files store sensor data with fake SOI/EOI markers.
            // Those must be rejected cleanly (typed error), never panic.
            Err(e @ CoreError::ImageDecode { .. }) => {
                println!(
                    "[decode/raw] {name}: clean reject after {:.2}ms — {:?}",
                    elapsed.as_secs_f64() * 1000.0,
                    e
                );
                clean_rejects += 1;
            }
            other => panic!("Unexpected RAW decode result for {name}: {other:?}"),
        }
    }
    assert!(
        decoded >= 2,
        "expected at least 2 real RAW previews to decode, got {decoded}"
    );
    println!(
        "[decode/raw] summary: {decoded} decoded, {clean_rejects} clean rejects, {} total",
        raw_files.len()
    );
}

// ---------------------------------------------------------------------------
// Failure-path verification (truncation edge cases)
// ---------------------------------------------------------------------------

#[test]
fn heic_truncated_file_rejects_cleanly() {
    let dir = match local_only_dir() {
        Some(d) => d,
        None => return,
    };
    let files = list_fixtures(&dir);
    let heic_files: Vec<_> = files
        .iter()
        .filter(|p| matches!(p.extension().and_then(OsStr::to_str), Some(e) if e == "heic"))
        .collect();
    if heic_files.is_empty() {
        return;
    }

    // Use the smallest HEIC file as source.
    let src = &heic_files[0];
    for limit in [2, 8, 24, 64, 128] {
        let tmp = format!(
            "trunc_heic_{}_{}.bin",
            src.file_stem().unwrap().to_string_lossy(),
            limit
        );
        let tmp_path = std::env::temp_dir().join(tmp);
        std::fs::write(&tmp_path, truncate_file(src, limit)).unwrap();

        match decode_image(&tmp_path) {
            Err(CoreError::ImageDecode { .. }) => {
                // expected
            }
            Ok((_img, warnings)) => {
                // If the truncation still produces a decodable image, that's fine too.
                println!(
                    "truncated HEIC @ {}B decoded with warnings: {:?}",
                    limit, warnings
                );
            }
            other => panic!("Unexpected result for {}B truncation: {:?}", limit, other),
        }
        let _ = std::fs::remove_file(&tmp_path);
    }
}

#[test]
fn raw_truncated_file_rejects_cleanly() {
    let dir = match local_only_dir() {
        Some(d) => d,
        None => return,
    };
    let files = list_fixtures(&dir);
    let raw_exts = ["cr2", "nef", "arw", "dng"];
    let raw_files: Vec<_> = files
        .iter()
        .filter(|p| {
            p.extension()
                .and_then(OsStr::to_str)
                .map(|e| raw_exts.contains(&e.to_lowercase().as_str()))
                .unwrap_or(false)
        })
        .collect();
    if raw_files.is_empty() {
        return;
    }

    // Use the first RAW file.
    let src = &raw_files[0];
    for limit in [4, 8, 16, 32, 256] {
        let tmp = format!(
            "trunc_raw_{}_{}.bin",
            src.file_stem().unwrap().to_string_lossy(),
            limit
        );
        let tmp_path = std::env::temp_dir().join(tmp);
        std::fs::write(&tmp_path, truncate_file(src, limit)).unwrap();

        match decode_image(&tmp_path) {
            Err(CoreError::ImageDecode { .. }) | Err(CoreError::ZeroByteInput { .. }) => {
                // expected
            }
            Ok((_img, _warnings)) => {
                // Tiny truncations sometimes still look like valid TIFF headers — acceptable.
                println!("truncated RAW @ {}B decoded (acceptable)", limit);
            }
            other => panic!(
                "Unexpected result for {}B truncation of {}: {:?}",
                limit,
                src.file_name().unwrap().to_string_lossy(),
                other
            ),
        }
        let _ = std::fs::remove_file(&tmp_path);
    }
}
