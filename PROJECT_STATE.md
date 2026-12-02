# RustMatte Project State

## Current Phase
Release Audit (session 2026-12-02) — Hidden Maximum/BEN2 visibility gating enforced; v1.1.0 reclassified as unreleased pending release gate resolution (see `docs/V1.1_RELEASE_GATES.md`).

## Last Session Summary (2026-12-02)
- Reclassified v1.1.0 status: the git tag `597730f` exists on `main` but **no GitHub Release has been published** for it. `PROJECT_STATE.md`, `README.md`, and `CHANGELOG.md` previously asserted v1.1.0 as released/ready; corrected to match the actual GitHub Releases API (only `v1.0.0` and `v0.1.0-rc1` carry published releases).
- Enforced Maximum (BEN2) `Hidden` visibility gate throughout the full stack:
  - `crates/core/src/manifest.rs`: manifest entry already has `status: ModelStatusKind::Hidden`; added `visible_manifest_entries()` function.
  - `crates/core/src/lib.rs`: re-exported `visible_manifest_entries`.
  - `crates/app/src-tauri/src/lib.rs`: `get_manifest_models`, `recommend_setup_model`, `download_model`, `import_model_file` now use `visible_manifest_entries` or `ensure_tier_acquisition_allowed`; added `ensure_tier_acquisition_allowed()` guard; import of `visible_manifest_entries` added.
  - `crates/app/src-tauri/src/settings.rs`: `sanitized()` tier validation accepts only `"quality" | "fast"`; `"maximum"` falls back to `"quality"`.
  - `crates/app/src/lib/wizard.ts`: `visibleManifestModels()` helper exported; `SetupWizard.svelte` and `SettingsModal.svelte` both filter to visible models only; `orderedCardIds` guards against hidden IDs.
  - `crates/app/src/lib/i18n.ts`: Maximum speed/RAM strings replaced with "not yet re-measured with final refine code" (EN + ID).
- Corrected misleading BEN2 measured benchmarks comment in manifest to note measurements predate D-032 refine and are UNVERIFIED pending re-measurement.
- Corrected Tauri `get_models_status` Maximum caveat from numeric claim to "source unpublished and unverified".
- Updated `README.md` installer sizes to measured values from GitHub Release API (v1.0.0 assets).
- Created `docs/V1.1_RELEASE_GATES.md` listing every gate with factual evidence, blockers, and required owner actions.
- Frontend tests: `npm test` 11/11 pass; `svelte-check` 0 errors/0 warnings.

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

## In Progress — `main` (v1.1.0, unreleased)
- Camera RAW & Apple HEIC/HEIF decoding: implemented and CI-verified; **behavior on real camera files UNVERIFIED** (Gate G-4).
- GPU DirectML (Windows) / CoreML (macOS): Windows DirectML verified by owner; **CoreML UNVERIFIED** on physical macOS hardware (Gate G-5).
- Maximum tier (BEN2 Base FP32): code path intact, **manifest `Hidden`, not acquirable** until Gate G-3 (SHA-256 verification, URL access, re-measurement with final refine code).

## Blocking Gates Before v1.1.0 Release
See `docs/V1.1_RELEASE_GATES.md` for full detail. Summary:
- G-3: BEN2 source URL unauthenticated access unverified; SHA-256 not cross-checked; no first-party hosted asset.
- G-4: No licensed real HEIC/RAW sample files; decode behavior unmeasured.
- G-5: CoreML runtime untested on physical Apple hardware.
- G-8: Fixture provenance attribution incomplete (15 TODO rows).
- G-9: Second-PC Windows installer test not performed.
- G-10: Product screenshots not captured.

## Next Step
1. Owner: review `docs/V1.1_RELEASE_GATES.md` and confirm which gates can be closed.
2. For G-3: download the BEN2 file locally and verify SHA-256 matches the pinned value; either host it on `models-v2` release or confirm the HuggingFace URL is publicly accessible without auth.
3. For G-4: provide public-domain HEIC and RAW sample files for `tests/fixtures/local-only/`.
4. Parent session: run `cargo build --workspace`, `cargo clippy`, `cargo test` to validate the Rust visibility changes from this session.

## Last Updated
2026-12-02
