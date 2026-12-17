# RustMatte Project State

## Current Phase
Phase B — **Export Options** (branch `feature-export-options`, session 2026-12-17). Implemented PNG/JPEG/lossless-WebP export, solid-background straight-alpha compositing, subject-bounds crop + padding + optional square canvas, format-aware collision naming, and `photo.jpg` overwrite protection across `crates/core`, `crates/cli`, and `crates/app` with zero new dependencies. Local commits only (unpushed, untagged).

## Last Session Summary (2026-12-17 — feature-export-options)
- **Capability check (`image 0.25.10`)**: PNG lossless, JPEG lossy (`quality 1..=100`), WebP lossless-only VP8L (`image-webp 0.2.4`). Zero new crates added.
- **Core (`crates/core/src/export.rs`)**: `ExportOptions`, `ExportFormat`, `ExportBackground`, `CropOptions` (default `alpha_threshold = 16`), crop-before-composite, straight-alpha defringed compositing, EXIF/ICC stripping, deterministic `<stem>_<ext>.<newext>`, same-file overwrite guard.
- **CLI (`crates/cli`)**: `--format png|jpeg|webp`, `--background transparent|<hex>`, `--crop`, `--padding <percent>`, `--square`, `--quality <1-100>`, strict validation, overwrite protection. SHA-256 bit-for-bit parity verified against `origin/main` across 3 fixtures (`produk1.jpg`, `rambut1.jpg`, `hewan1.jpg`) x 2 tiers (`quality`, `fast`).
- **Desktop App (`crates/app`)**: Advanced export controls (format, background + White/Black chips, crop/padding/square, JPEG quality slider / honest WebP lossless note), persisted in `settings.json`, wired into `Save`, `Save all`, and batch `output_folder`, with EN/ID i18n parity. Raw transparent cutout kept in preview cache so export changes do not require re-running inference.
- **Benchmarks & Review Sheet**: `bench/out/export/index.html` generated (gitignored). Normal fixture (`produk1`) and 24 MP Fast show ~0 MB peak RAM overhead from export options. 24 MP Balanced failed during ONNX inference (`bad allocation`) due to host free virtual commit (~2.05 GB available at test time), not export.

## Previous Session Summary (2026-12-02 — release-gate-fixes)
- **Owner decisions (`D-039`)**: next release is **v1.2.0**; no release split; GPU OFF by default in default/release builds; do not publish the v1.1.0 draft.
- **Task 1 GPU gating**: moved `ort/directml`+`ort/coreml` behind cargo feature `gpu` (default off) in `crates/core/Cargo.toml`; forwarded `gpu` in `crates/cli/Cargo.toml` and `crates/app/src-tauri/Cargo.toml`; `crates/core/src/session.rs` adds `gpu_feature_enabled()` and migrates `Auto`→CPU / errors on explicit GPU when feature off; `crates/app/src-tauri/src/settings.rs` migrates `auto|directml|coreml`→`cpu`.
- **Task 2 release guard (G-17)**: added `verify-ci` job to `.github/workflows/release.yml` requiring a successful CI run for the tagged SHA; `build-release` now `needs: verify-ci`.
- **Task 4 dirs stability**: compared `dirs 6.0.0` vs `7.0.0` in the local cargo registry — `src/lib.rs` byte-identical (SHA-256 `5DDA3B4B15ECE83C279896C3EAADBF612F892E86A98FF5241E924D2B00B91824`), both use `dirs-sys 0.5.0`; `data_local_dir`/`config_dir` unchanged; keep `=6.0.0` pinned (G-13/G-19 evidence recorded).
- **Task 3 Dependabot**: root cause = `@sveltejs/kit` TypeScript peer range blocks semver-major npm bumps (#1/#3/#9); patch/minor PRs (#6/#7/#8) cancelled only by flaky macOS CI. `dependabot.yml` grouping/ignore proposal recorded (owner approval required before commit).
- **Docs**: `docs/DECISIONS.md` (+D-039), `docs/TASKS.md` (Phase 6), `docs/V1.1_RELEASE_GATES.md`, `CHANGELOG.md`, `PROJECT_STATE.md`.
- **Blocked**: local `cargo build/test/clippy/deny` (MSVC `link.exe` absent); real HEIC/RAW fixtures (owner).
- Prior session (same day): Hidden Maximum/BEN2 visibility gating enforced across core/CLI/Tauri/TS; `npm test` 11/11; `svelte-check` 0/0.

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
1. Draft `v1.2.0` release published (owner authorized); **DONE** — v1.2.0 is now **Latest**.
2. Optional: verify screenshots on a real desktop session (current set is UI-rendered with mocked IPC).
3. Do not push tags/publish without owner approval; `release-gate-fixes` mirrors `main`.

## Next Session Handoff
- 2026-12-04: README bumped to v1.2.0 framing (`ca04eb3`); version bumped to 1.2.0 (`1aacb91`, CI `47269939008` green); tag `v1.2.0` pushed; **draft release created** (release workflow `47270321475` green, 8 assets, notes body).
- 2026-12-04: draft `v1.1.0` deleted (`gh release delete v1.1.0 --yes`); draft `v1.2.0` **published as full release + set Latest** (published `2026-12-04T05:43:02Z`).
- Draft `v1.1.0` deleted (`gh release delete v1.1.0 --yes`) — never published.
- Real bug found & fixed in `crates/core/src/raw.rs`; CI `47262437998` green.
- Remaining: optional real-desktop verification of screenshots. G-5 deferred (Windows-first), G-8 owner-confirmed, G-10 captured, G-12 deferred.

## Last Updated
2026-12-04
