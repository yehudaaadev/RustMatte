# RustMatte Project State

## Current Phase
Phase 6 — **v1.2.0 Release Gate Fixes** (branch `release-gate-fixes`, session 2026-12-04). GPU OFF by default (cargo feature `gpu`), release CI guard (G-17) added, dirs path stability verified, Dependabot root cause analyzed, docs updated. Local Rust quality gates via GNU/MinGW + `DOCS_RS=1`; MSVC linker absent locally. Real HEIC/RAW fixtures verified; decode bug found/fixed; BEN2 SHA-256 verified.

## Last Session Summary (2026-12-02 — release-gate-fixes)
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

## In Progress — `main` (v1.1.0, unreleased)
- Camera RAW & Apple HEIC/HEIF decoding: implemented and CI-verified; **behavior on real camera files UNVERIFIED** (Gate G-4).
- GPU DirectML (Windows) / CoreML (macOS): Windows DirectML verified by owner; **CoreML UNVERIFIED** on physical macOS hardware (Gate G-5).
- Maximum tier (BEN2 Base FP32): code path intact, **manifest `Hidden`, not acquirable** until Gate G-3 (SHA-256 verification, URL access, re-measurement with final refine code).

## Blocking Gates Before v1.1.0 Release
See `docs/V1.1_RELEASE_GATES.md` for full detail. Summary (as of 2026-12-04):
- G-3: BEN2 source URL accessible, SHA-256 verified locally (`9a8145c1…`); fresh download = 422,457,868 bytes ✅. Own asset not hosted — owner decision.
- G-4: **SATISFIED** for available samples (HEIC/RAW tested); peak memory UNMEASURED; raw.rs fallback bug fixed and CI green.
- G-5: CoreML runtime untested on physical Apple hardware; DirectML owner claim only.
- G-8: Fixture provenance attribution incomplete (15 TODO rows) — **OWNER ACTION**.
- G-9: Second-PC Windows installer test not performed — **OWNER ACTION**.
- G-10: Product screenshots captured (wizard step 1 UI; demo media in `docs/media/`) — **owner action** for full set.

## Next Step
1. Run full local quality gates from MSVC (x64 Native Tools / `vcvars64.bat`): `cargo fmt/clippy/test`, `cargo deny`, plus `npm run check`, `npm test`, `npm run build` in `crates/app`.
2. G-8 owner action: review 15 fixture TODO rows, confirm rights; G-9 owner action: 2nd PC install test.
3. G-15/G-16 owner action: delete draft v1.1.0 release; decide next release v1.2.0 when all gates closed.
4. Do not push/tag/publish without owner approval; branch `release-gate-fixes` is local-only.

## Next Session Handoff
- Task 5 / G-4 completed on 2026-12-04; BEN2 G-3 verified; G-10 screenshot captured. Latest CI run `47265740208` (HEAD `914ea12`) → **ALL SUCCESS** (Windows build/test, License, Frontend).
- Real bug found & fixed in `crates/core/src/raw.rs`; CI run `47262437998` green; final CI fix commit `914ea12` removed helper playwright test, re-run green (`47265740208`).
- Remaining owner actions: G-8 provenance, G-9 installer second PC, G-15 draft delete, G-5 CoreML.

## Last Updated
2026-12-04
