# RustMatte Roadmap

This roadmap reflects completed releases (`v1.0.0`, `v1.2.0`) and planned milestones. Scope focuses on offline-first, privacy-preserving image workflows without telemetry or cloud dependencies.

## v1.0.0 (Released 2026-11-26)
- Offline CPU background removal with two verified tiers: Fast (`U-2-Netp`) and Balanced (`BiRefNet Lite 512`), banded RGB color guided filter + 6-pass wavefront defringing.
- Mandatory 5-step bilingual setup wizard (EN/ID), resumable HTTP Range model downloader with SHA-256 verification, offline `.onnx` import, Settings modal, and per-photo model retry comparison.
- Windows NSIS installer (`embedBootstrapper`), CLI archives, and experimental macOS (`aarch64` `.dmg`) and Linux (`.AppImage`, `.deb`) builds.

## v1.2.0 (Released 2026-12-04, Windows-first)
- *Note: `v1.1.0` was tagged on `main` (`597730f`) but never published; superseded by `v1.2.0` (`D-039`).*
- **Apple HEIC / HEIF decoding** (pure-Rust via `heic-rs`) and **Camera RAW embedded JPEG preview extraction** (`.CR2`, `.NEF`, `.ARW`, `.DNG`; output equals embedded preview size; 1 of 4 tested DNG variants cleanly rejected; verified locally on real sample files).
- **GPU execution providers** (DirectML/CoreML) gated behind the default-off `gpu` cargo feature (CPU remains the default).
- **Release workflow CI guard** requiring a passing CI run for the tagged commit before building release artifacts.
- `Maximum` tier (`BEN2 Base FP32`) remains hidden in the model manifest.

## v1.x (Workflow Polish & Hardware Coverage)
- **Crop-to-subject** export option in desktop UI.
- **Additional export formats** (WebP and configurable JPEG/solid backgrounds alongside PNG).
- **Benchmarks and verification on wider hardware** (physical macOS Apple Silicon + CoreML, Linux desktop, low-RAM 8 GB laptops, DirectML GPUs).
- **Full RAW demosaicing** evaluation (Phase 2 beyond embedded JPEG preview).
- **Maximum tier (`BEN2 Base FP32`)** post-`D-032` CPU/RAM re-measurement and first-party hosting decision.
- Optional manual refine brush and preset marketplace/passport canvas dimensions.

## v2.0 (Upscaling & Browser Offline App)
- **Local AI Upscaler** (Real-ESRGAN ONNX with image tiling and strict memory cap).
- **Browser / PWA version** (`web/` using WASM / WebGPU) for offline processing on tablets and phones without installation.

## v3.0 (Native Mobile)
- **Android application** (after desktop and WASM pipelines are stable).
