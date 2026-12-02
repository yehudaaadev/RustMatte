# RustMatte Project State

## Current Phase
Phase 6 — **v1.2.0 Release Gate Fixes** (branch `release-gate-fixes`, session 2026-12-02). GPU OFF by default (cargo feature `gpu`), release CI guard (G-17) added, dirs path stability verified, Dependabot root cause analyzed, docs updated. Local Rust quality gates remain blocked by missing MSVC linker. **HEIC/RAW fixtures are now present locally** in `tests/fixtures/local-only/`; decode verification is the next task.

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
See `docs/V1.1_RELEASE_GATES.md` for full detail. Summary:
- G-3: BEN2 source URL unauthenticated access unverified; SHA-256 not cross-checked; no first-party hosted asset.
- G-4: Licensed HEIC/RAW fixtures downloaded locally (`tests/fixtures/local-only/`); decode behavior still unmeasured, pending next session.
- G-5: CoreML runtime untested on physical Apple hardware.
- G-8: Fixture provenance attribution incomplete (15 TODO rows).
- G-9: Second-PC Windows installer test not performed.
- G-10: Product screenshots not captured.

## Next Step
1. Run local Rust quality gates from an x64 Native Tools / `vcvars64.bat` shell: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace -j 2`, `cargo deny check licenses advisories`, plus `npm run check`, `npm test`, `npm run build` in `crates/app`.
2. For G-4 / Phase 6 Task 5: fixtures are already saved in `tests/fixtures/local-only/` (6 HEIC from `heic-rs`, MIT/Apache; CR2/NEF/ARW/DNG from `raw.pixls.us`, CC0). Run decode/measurement tests; sources and SHA-256 are in `SOURCES.local.md`.
3. For G-3: verify BEN2 SHA-256 against a downloaded file and host on `models-v2` or confirm unauthenticated HuggingFace access.
4. Owner: delete the draft v1.1.0 GitHub Release (never publish); approve merging Dependabot #6/#7/#8; decide on `dependabot.yml` proposal.
5. Do not push/tag/publish without owner approval; branch `release-gate-fixes` is local-only.

## Next Session Handoff
- Trigger word: **"lanjut"**.
- Scope: Phase 6 Task 5 / Gate G-4 — run HEIC/RAW decode tests, record results, update docs.
- Test file already written: `crates/core/tests/fixture_decode_tests.rs` (4 tests: HEIC decode, RAW decode, HEIC truncation, RAW truncation; skips gracefully if fixtures absent).
- Fixtures already in `tests/fixtures/local-only/` (6 HEIC MIT/Apache, 4 RAW CC0); SHA-256 + URLs in `SOURCES.local.md`.
- Linker blocker: MSVC absent, MinGW 6.3 fails `dlltool` on `windows-sys`. MinGW 14.2.0 (posix/seh/ucrt) downloaded to `C:\Users\Admin\AppData\Local\Temp\mingw_new\extracted\mingw64\` — try `$env:PATH = "C:\Users\Admin\AppData\Local\Temp\mingw_new\extracted\mingw64\bin;$env:PATH"; $env:DOCS_RS="1"; $env:RUSTFLAGS="-C linker=x86_64-w64-mingw32-gcc"; rustup run 1.98.1-x86_64-pc-windows-gnu cargo test -p rustmatte-core --test fixture_decode_tests -- --nocapture`. If that still fails, install MSVC Build Tools (winget: Microsoft.VisualStudio.2022.BuildTools) or run from x64 Native Tools prompt.
- After tests pass: update `docs/TASKS.md` Task 5 checkbox + `docs/V1.1_RELEASE_GATES.md` G-4 with measured values, commit, push to `main`.

## Last Updated
2026-12-02
