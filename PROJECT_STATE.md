# RustMatte Project State

## Current Phase
Phase B — **Export Options** + **v1.2.x Hygiene Audit** merged into `main` (2026-12-17). Implemented PNG/JPEG/lossless-WebP export, solid-background straight-alpha compositing, subject-bounds crop + padding + optional square canvas, format-aware collision naming, and `photo.jpg` overwrite protection across `crates/core`, `crates/cli`, and `crates/app` with zero new dependencies; documentation synced with `v1.2.0` and local-only HEIC/RAW fixture provenance recorded.

## Last Session Summary (2026-12-17 — feature-export-options)
- **Capability check (`image 0.25.10`)**: PNG lossless, JPEG lossy (`quality 1..=100`), WebP lossless-only VP8L (`image-webp 0.2.4`). Zero new crates added.
- **Core (`crates/core/src/export.rs`)**: `ExportOptions`, `ExportFormat`, `ExportBackground`, `CropOptions` (default `alpha_threshold = 16`), crop-before-composite, straight-alpha defringed compositing, EXIF/ICC stripping, deterministic `<stem>_<ext>.<newext>`, same-file overwrite guard.
- **CLI (`crates/cli`)**: `--format png|jpeg|webp`, `--background transparent|<hex>`, `--crop`, `--padding <percent>`, `--square`, `--quality <1-100>`, strict validation, overwrite protection. SHA-256 bit-for-bit parity verified against `origin/main` across 3 fixtures (`produk1.jpg`, `rambut1.jpg`, `hewan1.jpg`) x 2 tiers (`quality`, `fast`).
- **Desktop App (`crates/app`)**: Advanced export controls (format, background + White/Black chips, crop/padding/square, JPEG quality slider / honest WebP lossless note), persisted in `settings.json`, wired into `Save`, `Save all`, and batch `output_folder`, with EN/ID i18n parity. Raw transparent cutout kept in preview cache so export changes do not require re-running inference.
- **Benchmarks & Review Sheet**: `bench/out/export/index.html` generated (gitignored). Normal fixture (`produk1`) and 24 MP Fast show ~0 MB peak RAM overhead from export options. 24 MP Balanced failed during ONNX inference (`bad allocation`) due to host free virtual commit (~2.05 GB available at test time), not export.

## Previous Session Summary (2026-12-17 — hygiene-v1.2.1)
- **Docs & provenance sync**: Updated `README.md`, `CHANGELOG.md`, `MODELS.md`, `docs/ROADMAP.md`, `docs/RELEASING.md`, and `tests/fixtures/PROVENANCE.md` to match published `v1.2.0` (removed stale `v0.1.0` installer names/sizes, sourced comparison table claims with 2026-12-17 verification date, documented RAW embedded preview resolution limit, 1 unsupported DNG, default-off `gpu` feature, hidden `Maximum` tier, and local-only HEIC/RAW fixture provenance + CI skip behavior).
- **Dependabot, CI guard, & signing audit**: Audited open PRs (#11–#15; PR #14 `serde_json 1.0.157` fixes 3 RustSec advisories), release workflow CI guard (`P-036`), and Windows code signing options. No `v1.2.1` release cut from hygiene alone (`D-040`).

## Done
- **v1.0.0 Officially Released** (2026-11-26, tag `3bafc9d`):
  - Full end-to-end background removal engine with offline ONNX Runtime CPU inference.
  - Two verified tiers: Fast (`U-2-Netp`, 4.36 MB) and Balanced (`BiRefNet Lite 512`, 183 MB).
  - Banded RGB Color Guided Filter and 6-pass wavefront defringing bounding 24 MP peak memory to ~2.19 GB / ~499 MB.
  - Resumable HTTP Range downloader with SHA-256 verification and atomic rename.
  - Mandatory 5-step guided setup wizard with RAM detection and questionnaire recommendation.
  - Dedicated Settings modal with model cache management and per-photo model retry comparison.
  - Visual design tokens strictly tuned for WCAG AA (>= 4.5:1) contrast in Light and Dark themes.
  - Bilingual English and Indonesian interface with 100% dictionary synchronization.
  - Multi-OS GitHub Release published (`RustMatte_1.0.0_x64-setup.exe`, `.dmg`, `.AppImage`, `.deb`, CLI archives).

## In Progress — `main` (v1.2.0, unreleased; draft prepared)
- Camera RAW & Apple HEIC/HEIF decoding: implemented and **verified against real sample files** (Gate G-4: 6/6 HEIC, 3/4 RAW; 1 DNG clean-rejected).
- GPU DirectML (Windows) / CoreML (macOS): gated behind default-off `gpu` feature; Windows DirectML verified by owner during development; **CoreML UNVERIFIED** on physical macOS hardware (Gate G-5).
- Maximum tier (BEN2 Base FP32): code path intact, **manifest `Hidden`, not acquirable** until Gate G-3 (SHA-256 verified locally; own hosted asset pending owner decision).
- **Draft release `v1.2.0` created** (2026-12-04): tag `v1.2.0` (`3a68bdf`, commit `1aacb91`), release workflow `47270321475` success, 8 assets, notes body set; **unpublished**.

## Blocking Gates Before v1.2.0 Release
See `docs/V1.1_RELEASE_GATES.md` for full detail. **v1.2.0 is Windows-first; macOS and Linux are out of scope for this release.** Summary (as of 2026-12-04):
- G-3: BEN2 source URL accessible, SHA-256 verified locally (`9a8145c1…`); fresh download = 422,457,868 bytes ✅. Own asset not hosted — owner decision.
- G-4: **SATISFIED** for available samples (HEIC/RAW tested); peak memory UNMEASURED; raw.rs fallback bug fixed and CI green.
- G-5: ⏭️ **DEFERRED** (owner decision) — Windows-first release; CoreML/macOS out of scope. DirectML verified by owner on Windows.
- G-8: ✅ **OWNER-CONFIRMED** (2026-12-04) — fixture rights reviewed; `TODO(owner)` placeholders to be scrubbed later.
- G-9: ✅ **OWNER-REPORTED PASS** — installer ran cleanly on a second Windows PC.
- G-10: ✅ captured — `first-run-dialog.png`, `main-dropzone.png`, `comparison-slider.png` (+ existing `wizard-step1-language.png`) in `docs/screenshots/`; rendered from the real Svelte UI in headless Chromium with the Tauri IPC mocked (not the native binary).
- G-12/G-18: ⏭️ **DEFERRED** (owner decision) — all open Dependabot PRs deferred for v1.2.0.
- G-15/G-16: ✅ draft `v1.1.0` deleted; **draft `v1.2.0` PUBLISHED** (full release, set Latest, `2026-12-04T05:43:02Z`).

## Next Step
1. Owner reviews and merges `hygiene-v1.2.1` (doc-only; **no v1.2.1 release needed**).
2. Owner updates GitHub `v1.0.0` release notes with the provided measured text.
3. Owner merges Dependabot PRs in recommended order (starting with **#14 `serde_json 1.0.157`** to restore green `cargo deny` advisories, then #15, #13, #12, #11), and approves `.github/dependabot.yml` grouping/ignore rules + `release.yml` CI guard tightening.
4. Proceed to **Phase B (`feature-export-options`)** after deciding whether WebP stays lossless-only via pinned `image 0.25.10` (zero new dependencies).

## Last Updated
2026-12-17
