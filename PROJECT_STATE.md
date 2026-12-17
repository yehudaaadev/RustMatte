# RustMatte Project State

## Current Phase
Post-v1.2.0 Maintenance — **v1.2.x Hygiene Audit** (branch `hygiene-v1.2.1`, local only, session 2026-12-17). Documentation synced with published `v1.2.0`; HEIC/RAW local-only fixture provenance documented; GitHub state, Dependabot PRs (#11–#15), release CI guard, and Windows code signing options audited. **No v1.2.1 release needed from this branch** (documentation-only changes).

## Last Session Summary (2026-12-17 — hygiene-v1.2.1)
- **Toolchain & quality gates (Windows 11 Pro, i5-10400, 16 GB RAM, Rust 1.98.1, VS 2022 BuildTools `vcvars64.bat`)**:
  - `cargo fmt --all -- --check`: PASS.
  - `cargo clippy --workspace --all-targets -j 2 -- -D warnings`: PASS (note: `-j 2` required on Windows MSVC to avoid `0xc0000409`).
  - `cargo test --workspace -j 2`: PASS (`84 passed, 0 failed, 2 ignored` across workspace unit/integration suites).
  - `cargo deny check licenses advisories`: `licenses ok`, **`advisories FAILED`** due to 3 RustSec vulnerabilities in pinned `serde_json =1.0.154` (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`, all fixed in `1.0.157` / PR #14) plus yanked warnings (`pin-project-lite`, `serde 1.0.229`).
  - Frontend (`crates/app`): `npm test` (`12/12`), `npm run check` (`0 errors, 0 warnings`), `npm run build` (`vite 8.3.8`) all PASS.
  - Supported Windows release builds: `cargo build --release -j 2 --bin rustmatte` PASS (`4m 13s`); `npx tauri build --bundles nsis` (`CARGO_BUILD_JOBS=2`) PASS (`5m 52s`, `RustMatte_1.2.0_x64-setup.exe`, `9.96 MiB`).
- **Docs & provenance sync**: Updated `README.md`, `CHANGELOG.md`, `MODELS.md`, `docs/ROADMAP.md`, `docs/RELEASING.md`, and `tests/fixtures/PROVENANCE.md` to match published `v1.2.0` (removed stale `v0.1.0` installer names/sizes, sourced comparison table claims with 2026-12-17 verification date, documented RAW embedded preview resolution limit, 1 unsupported DNG, default-off `gpu` feature, hidden `Maximum` tier, and local-only HEIC/RAW fixture provenance + CI skip behavior).
- **Dependabot & Vite 8.4.1 throwaway test**: Audited all 5 open PRs (#11–#15). PR #14 (`serde_json 1.0.154 -> 1.0.157`) is the only PR green on all 3 CI jobs and unblocks `License and Security Audit` for the remaining PRs. Tested `vite 8.3.8 -> 8.4.1` on a throwaway branch: `npm test` (12/12), `npm run check` (0/0), and `npm run build` all passed; throwaway branch deleted. Noted `.github/dependabot.yml` currently lacks `groups` and `ignore` rules.
- **Release CI guard audit**: `.github/workflows/release.yml` blocks missing, running, and partially failed CI runs, but uses `[.workflow_runs[] | select(.conclusion=="success")] | length >= 1` which could allow a stale historical green run to mask a newer failed run on the same SHA. Fix proposed in report (not yet applied).
- **GitHub state**: 4 published releases (`v1.2.0`, `v1.0.0`, `v0.1.0-rc1`, `models-v1`), 5 open PRs (#11–#15), 10 closed PRs (#10 merged; #1–#9 Dependabot closed unmerged), 0 issues, Discussions disabled (`has_discussions: false`).
- **Windows signing research**: Documented SignPath Foundation, paid OV/EV certs, and Azure Artifact Signing (formerly Trusted Signing) from primary sources (2026-12-17).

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
