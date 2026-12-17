# Architectural Decisions Log

Rule: Every non-trivial decision made by the agent must be appended to this log. Decisions marked `pending` require explicit owner approval before implementation. Conflicting past decisions must be marked `superseded` with a pointer to the superseding decision.

Format:
- ID: Unique sequential identifier (D-001, D-002, ...)
- Date: YYYY-MM-DD
- Decision: Concise statement of what was decided
- Reason: Why this choice was made
- Status: accepted | pending | superseded
- Alternatives considered: Other options evaluated and why they were rejected

---

## Accepted Decisions

### D-001: Rust Core
- Date: 2026-11-24
- Decision: Use Rust (stable, 2021 edition or newer) as the core language.
- Reason: High performance, deterministic memory safety, small binary footprint, and cross-platform compilation without runtime bloat.
- Status: accepted
- Alternatives considered: Python (too heavy for desktop installers, requires Python runtime), C++ (memory safety risks).

### D-002: Cargo Workspace Architecture
- Date: 2026-11-24
- Decision: Structure the project as a Cargo workspace with distinct crates: `rustmatte-core` (library), `rustmatte-cli` (binary), and `crates/app` (Tauri 2, in Phase 3).
- Reason: Enforces strict separation of concerns; keeps core logic free of UI and CLI dependencies.
- Status: accepted
- Alternatives considered: Monolithic single-crate repository (leads to entangled UI and business logic).

### D-003: ONNX Inference via `ort` Crate
- Date: 2026-11-24
- Decision: Use the `ort` crate for ONNX Runtime bindings, pinning the exact version.
- Reason: Industry standard for running vision models across varied hardware execution providers.
- Status: accepted
- Alternatives considered: Tract (pure Rust, but lacks full operator support for modern segmentation models), Burn.

### D-004: Tauri 2 for Desktop Application
- Date: 2026-11-24
- Decision: Use Tauri 2 for the desktop GUI.
- Reason: Lightweight installers, low RAM usage, uses OS webview, strong cross-platform support.
- Status: accepted
- Alternatives considered: Electron (heavy installer bloat, high RAM usage), Iced/Slint (less flexible web ecosystem for sliders and previews).

### D-005: Model Download on Demand (Not Committed to Git or Bundled in v1.0)
- Date: 2026-11-24
- Decision: Models download on first run to the OS app data directory, verified by SHA-256; never commit weights to git and never bundle in v1.0 installer.
- Reason: Keeps installer and git repository sizes minimal; avoids redistributing third-party weights directly.
- Status: accepted
- Alternatives considered: Bundling model inside v1.0 installer (deferred to a separate optional task post-v1.0), Git LFS.

### D-006: Fully Offline Operation
- Date: 2026-11-24
- Decision: Application operates completely offline after the initial model download.
- Reason: User privacy; images never leave the local machine.
- Status: accepted
- Alternatives considered: Cloud API inference (violates privacy premise, requires subscriptions and servers).

### D-007: One Phase Per Session Protocol
- Date: 2026-11-24
- Decision: Enforce one phase per session, verified by running real tests and commands.
- Reason: Prevents agent hallucination, uncontrolled scope expansion, and broken state progression.
- Status: accepted
- Alternatives considered: Unconstrained multi-phase autonomous execution (high risk of cumulative errors).

### D-008: English and Indonesian UI Localization
- Date: 2026-11-24
- Decision: Support both English and Indonesian language interfaces in v1.0.
- Reason: Core target demographic includes Indonesian online sellers, content creators, and students.
- Status: accepted
- Alternatives considered: English-only initial release.

### D-011: Frontend UI Framework
- Date: 2026-11-24
- Decision: Adopt Svelte with TypeScript for the Tauri 2 desktop UI.
- Reason: Minimal runtime overhead, fast DOM reactivity, small bundle size compared to React, and simple component architecture.
- Status: accepted
- Alternatives considered: React (larger runtime footprint, more complex re-render cycles).

### D-012: Project Name (RustMatte)
- Date: 2026-11-24
- Decision: Rename project from placeholder LocalBG to **RustMatte** (crate and repository slug: `rustmatte`).
- Reason: Retired LocalBG because it is too common. The name reflects the technical focus (alpha matting / background removal in Rust).
- Trademark note: Using "rust" in a repo/crate name is permissible under the Rust Foundation trademark policy when referring to the Rust language, but the name must not be used as a standalone brand, logo, or commercial domain that incorporates the Rust trademark without checking the Rust Foundation trademark policy. Added disclaimer to README.
- Status: accepted
- Alternatives considered: LocalBG (retired placeholder).

### D-013: Model Selection Strategy and RMBG-2.0 Rejection
- Date: 2026-11-24
- Decision: Reject RMBG-2.0 as default model. Establish BiRefNet_lite (MIT, Swin-T backbone) as default candidate and ISNet as secondary candidate. Final selection will be decided in Phase 1 via CPU benchmark on `tests/fixtures`.
- Reason: RMBG-2.0 weights are licensed under CC BY-NC 4.0, which strictly prohibits commercial use. Our core users (online sellers, photographers) process images commercially, making RMBG-2.0 legally hazardous. Previous size claims were incorrect (actual ONNX size is ~234MB to ~1GB). Additionally, third-party ONNX exports must be verified for operator compatibility (e.g. deformable convolution) on CPU.
- Status: accepted
- Alternatives considered: RMBG-2.0 (rejected due to non-commercial license and large size). Supersedes D-009.

### D-014: Project License (GPL-3.0-or-later)
- Date: 2026-11-24
- Decision: Adopt the **GNU General Public License v3.0 or later (GPL-3.0-or-later)** for the project source code.
- Reason: Genuine open source that guarantees software freedom; forces commercial proprietary forks to publish their source code; fully compatible with MIT/Apache-2.0 dependencies and MIT model weights. Note: GPL does NOT forbid selling copies.
- Status: accepted
- Alternatives considered: PolyForm Noncommercial (rejected because it is not open source and forbids business use by sellers/photographers), MIT/Apache-2.0 (allows proprietary closed-source relicensing and selling without sharing improvements). Supersedes D-010.

### D-015: ORT Session Configuration for BiRefNet CPU Inference
- Date: 2026-11-24
- Decision: For `BiRefNet_lite` on CPU with `ort` 2.0.0-rc.15, disable the default memory pattern (`with_memory_pattern(false)`) and enable environment system allocators (`with_config_entry("session.use_env_allocators", "1")`).
- Reason: The default `BFCArena` allocator fails during the unrolled ASPP deformable convolution step with `BFCArena::AllocateRawInternal Failed to allocate memory for requested buffer of size 822083584` in `/decoder/decoder_block1/dec_att/aspp_deforms.2/atrous_conv/Sum`. Using OS environment allocators completely bypasses the arena allocation failure and allows stable CPU inference. Verified in Phase 1B ORT sweep: D-015 reduces peak Working Set by 1.33 GB (3,995 MB vs 5,331 MB).
- Status: accepted
- Alternatives considered: Using default arena allocator (fails with runtime crash), exporting custom ONNX without deformable convolution (untested, may reduce mask accuracy).

### D-016: v1.0 Scope, Image Formats, and Backlog Segregation
- Date: 2026-11-24
- Decision: Restrict v1.0 input formats to JPEG, PNG, WebP, and BMP. Move camera RAW and HEIC decoding to v1.1 (first step for RAW: extract embedded preview JPEG). Move standalone photo compression utility to v1.x backlog. Add fast mode option (early downscale of large images to reduce decode time and memory).
- Reason: HEIC requires complex cross-platform C library linkage, and RAW requires demosaicing and color profile management. Fast mode reduces decode latency and memory usage on large images without altering fixed model inference time.
- Status: accepted
- Alternatives considered: Full RAW/HEIC in v1.0 (rejected due to cross-platform compilation risk).

### D-017: Platform Tiering and Default Execution Provider
- Date: 2026-11-24
- Decision: Set CPU as the default execution provider across all platforms. Keep hardware execution providers (DirectML on Windows, CoreML on macOS) as optional Cargo-feature-gated settings with automatic CPU fallback (note: v0.1 release binaries compile CPU-only; see D-030/D-031). Designate Windows as the primary v1.0 target with full manual testing and WebView2 bootstrapper. Label macOS and Linux as experimental until physically tested, while building and testing in CI from Phase 0. Move Android to v3.
- Reason: Guarantees reliable out-of-the-box operation on standard PCs without discrete GPUs or specialized driver setups.
- Status: accepted
- Alternatives considered: DirectML as default (unstable across varied hardware without fallback), immediate mobile support.

### D-018: Default AI Model and Two-Tier Architecture Selection
- Date: 2026-11-24
- Decision: Adopt Two-Tier Model Architecture (Final):
  1. Default Quality Tier: `BiRefNet_lite_512` (183 MB ONNX, MIT license).
  2. Optional Fast Tier: `U-2-Netp` (4.36 MB ONNX, Apache-2.0 license). Mandatory honest caveat wherever described: "best for people and products on clean backgrounds; may leave smears on fur or textured backgrounds."
  3. `BiRefNet_lite_1024`, `ISNet`, `fp16`, and `q8` variants are out of scope.
- Status: accepted
- Reason: Balances commercial licensing safety, sub-4s latency on consumer CPUs, and crash-free memory consumption.
- Alternatives considered: Single model BiRefNet 1024 (deferred due to memory exhaustion/crash), ISNet (dropped due to dataset non-commercial terms), U2Netp as only model (lacks micro-detail on hair).

### D-019: Model Downloader, Cache Strategy, and Integrity Verification
- Date: 2026-11-24
- Decision: Implement download-on-first-run with user consent (`[y/N]` interactive prompt or `--yes`). Models are checked against a pinned manifest (`expected_size` and lowercase SHA-256). Stored in the OS local application data directory (`dirs::data_local_dir()`). Dual-source hosting plan: primary placeholder for project GitHub Release asset (`TODO(owner)`), fallback to upstream HuggingFace export. Pure-Rustls blocking HTTP client (`ureq = "=2.10.1"`). Downloads write to temporary `.part` files, streaming size caps prevent decompression/oversize attacks, and files are atomically renamed only after SHA-256 verification passes. HTTP chunk resume is deferred to the backlog.
- Status: accepted
- Reason: Keeps the v1.0 installer small without bundling hundreds of megabytes of model weights, guarantees privacy (zero network access outside explicit model download), and prevents corruption or tampering via cryptographic checksum verification.
- Alternatives considered: Bundling models in installer (violates size goals), unverified dynamic URLs (security vulnerability), async runtime like Tokio/Reqwest (adds bloat and compile complexity for a one-time sequential task).

### D-020: Batch Processing Architecture, Deterministic Collision Handling, and Memory Bounding
- Date: 2026-11-24
- Decision: Batch folder processing runs strictly sequentially using a single shared ORT session (`Remover`) initialized once. Do not use Rayon or multi-image concurrent thread pools. Peak working set is strictly bounded to exactly 1 full-resolution image in RAM at any given time by immediately dropping and flushing image buffers after writing to disk. Output collision handling resolves deterministically using `<stem>_<ext>.png` when stems conflict within the same directory. Tri-state exit codes: `0` (all ok/skipped), `1` (total failure / bad args), `2` (partial failure).
- Status: accepted
- Reason: Prevents CPU cache thrashing and memory spikes that occur when running multiple high-resolution neural network inferences concurrently on consumer hardware. Guarantees flat, leak-free memory usage across 100+ images while ensuring deterministic, zero-data-loss output naming.
- Alternatives considered: Threadpool/Rayon parallel image queue (exhausts RAM on large images, high contention on ORT intra-op threads), overwriting on collision (data loss risk).

### D-021: Post-Processing Edge Refinement Pipeline (Fast Guided Filter, Selective Feathering, and Color Defringing)
- Date: 2026-11-24
- Decision: Implement an $O(N)$ separable 2D box-filtered Guided Filter ($r = 4, \epsilon = 10^{-4}$) using original grayscale luminance as guidance to align segmentation boundaries with fine strands of hair and subtle edges. Apply selective transition zone feathering locking definite foreground ($\ge 0.95$) to opaque ($255$) and definite background ($\le 0.05$) to transparent ($0$) to prevent interior softness. Implement a $5 \times 5$ boundary color defringing pass that extrapolates adjacent solid foreground RGB into semi-transparent boundary pixels ($\alpha < 235$) to decontaminate background color bleed and eliminate colored halos. Enable refinement by default in `Remover`, with an opt-out CLI flag `--no-refine`.
- Status: accepted
- Reason: Substantially elevates cutout quality on challenging hair, fur, and clothing silhouettes while adding negligible CPU runtime overhead (measured 25 ms on 1MP, 177 ms on 2MP; well below 300 ms budget).
- Owner Approval (2026-11-25): Default refine level `standard` approved by owner after inspecting three desktop app results (`rambut1` Quality, `baju1` Fast, `hewan2` Fast). **Caveat**: Refined `24 MP` outputs and saturated-color backgrounds have **not** yet been reviewed by the owner.
- Alternatives considered: Global Gaussian blur (causes interior softness and boundary bleeding), secondary neural matting network such as ViTMatte (adds hundreds of megabytes of model weight overhead and multi-second latency, violating lightweight offline desktop requirements).

### D-022: Hardware Execution Providers (DirectML/CoreML) and Multi-Stage Graceful CPU Fallback
- Date: 2026-11-24
- Decision: Add optional hardware execution providers (`directml` for Windows DirectX 12 GPUs, `coreml` for Apple Silicon/Neural Engine on macOS) gated behind cargo feature flags. Maintain pure CPU as the default provider (`--device cpu` per D-017). Prebuilt v0.1 release binaries compile CPU-only (`default = []`). Implement two-stage graceful fallback to CPU: (1) during session initialization if the EP cannot be registered or committed, and (2) during inference execution if the EP raises a runtime error (e.g., DirectX `8007000E` out-of-memory during fused graph compilation on low-VRAM GPUs). Before retrying inference on CPU, the failed hardware session is explicitly dropped to release all GPU/system memory buffers back to the OS.
- Status: accepted
- Reason: Unlocks hardware acceleration for models on compatible GPUs (measured 328 ms inference on Fast tier with DirectML vs 464 ms on CPU) while guaranteeing 100% crash-free stability across heterogeneous hardware configurations without fatal aborts.
- Alternatives considered: Crashing on GPU out-of-memory (poor UX), enforcing GPU by default (breaks headless/older machines).

### D-023: Desktop IPC Preview Cache via Scoped Asset Protocol & Per-Tier Session Caching
- Date: 2026-11-25
- Decision: Eliminate Base64 image payloads over Tauri IPC. Write bounded preview PNGs (`<= 1600 px` longest side) to `$APPCACHE/previews/` and serve them via Tauri's `assetProtocol` scoped strictly to `$APPCACHE/previews/**` under a strict CSP (no remote origins, no `unsafe-eval`, no `shell` or `fs` plugins). Maintain one cached `Remover` session per `ModelTier` in `AppState`, reloading only when tier options (`ExecutionProvider`, refine flag, threads) change. Persist user settings atomically to `settings.json` in `app_config_dir`.
- Status: accepted
- Reason: Sending full-resolution 24MP PNGs as Base64 strings over JSON IPC spikes memory and stalls WebView2 serialization, while reloading `BiRefNet` wastes ~3.7s per image. Scoped `asset:` URLs keep IPC messages tiny, enforce least-privilege filesystem access, and clean up automatically on exit.
- Alternatives considered: Base64 data URLs over IPC (excessive RAM/latency on large images), unrestricted `assetProtocol` scope `**/*` (overly broad filesystem exposure to the webview).

### D-024: Desktop UI/UX Architecture, Virtualized Queue, Zero-Dep Testing, and Backlog Scope
- Date: 2026-11-25
- Decision: Implement the PRD Section 8 single-screen layout using pure Svelte 5, system fonts, windowed thumbnail rendering for large queues, zero external i18n/UI libraries, and Node's built-in `node --test` TypeScript runner (`v26.13.0`) for frontend unit tests. Enforce `never_use_network` in Rust alongside SHA-256 verified manual `.onnx` import. Defer `crop to subject` and `WebP / additional export formats` to the post-v1.0 backlog (`docs/TASKS.md`) so Phase 3B exports PNG cleanly without extra scope.
- Status: accepted
- Reason: Keeps desktop dependencies minimal, ensures zero-freeze scrolling on 100+ photo queues, preserves offline guarantees, and avoids unrequested format/crop scope creep before v1.0 stabilization.
- Alternatives considered: Adding Vitest / i18next / Tailwind (unnecessary dependency bloat and license surface).

### D-025: Windows NSIS Installer (`embedBootstrapper`), Single-Source Versioning, and Draft Prereleases
- Date: 2026-11-25
- Decision: Standardize Windows desktop distribution on NSIS (`-setup.exe`, `currentUser` installMode) with `webviewInstallMode: "embedBootstrapper"` (`~1.8 MB`), omit `"version"` from `tauri.conf.json` so `Cargo.toml` `[workspace.package].version` is the single source of truth (enforced alongside `package.json` in CI), build macOS `aarch64` `.dmg` (Apple Silicon only; cheap Intel `x86_64-apple-darwin` cross-target build deferred unless requested) and Linux `ubuntu-22.04` `.AppImage`/`.deb`, upgrade GitHub Actions to Node-24-compatible major versions, and publish `v*` tag builds as **draft prereleases** with consolidated `SHA256SUMS.txt`. No code-signing keys or auto-updater.
- Status: accepted
- Reason: NSIS produces a compact `9.69 MiB` installer without WiX/VBSCRIPT constraints, handles missing WebView2 reliably via `embedBootstrapper` (avoiding ~127 MB offline WebView2 bloat), and draft prereleases prevent unverified tags from going public before checksum/OS inspection.
- Alternatives considered: MSI WiX installer (requires Windows-only WiX + VBSCRIPT feature, larger overhead for single-user desktop installs), `offlineInstaller` WebView2 (~127 MB size penalty), adding an auto-updater (adds unwanted background network checks).

### D-026: Public Community Governance, Dependabot Cadence, and Fixture Provenance Escalation
- Date: 2026-11-25
- Decision: Adopt verbatim Contributor Covenant v2.1 (`CODE_OF_CONDUCT.md`), private security reporting via GitHub Security Advisories (`SECURITY.md`), weekly Dependabot PRs for Cargo, npm (`/crates/app`), and GitHub Actions (`.github/dependabot.yml`), and flag all unverified/human-subject photographic fixtures in `tests/fixtures/PROVENANCE.md` (`TODO(owner)`) for explicit owner review rather than silently deleting or rewriting git history.
- Status: accepted
- Reason: Ensures transparent contributor terms (`GPL-3.0-or-later`), continuous security updates, and protects against accidental redistribution of unverified or identifiable-person photos without taking destructive `git filter-repo` actions without owner consent.
- Alternatives considered: Skipping provenance audit or rewriting git history automatically (risks data loss or force-push conflicts without owner approval).

### D-027: Banded Guided Filter (`GUIDED_BAND_HEIGHT = 128`) and Reverse-DNS Identifier (`io.github.yehudaaadev.rustmatte`)
- Date: 2026-11-25
- Decision: Refactor `crates/core/src/refine.rs` (`guided_filter` and `refine_mask_guided`) to process 128-row horizontal bands with `4 * radius` halos and direct `DynamicImage` pixel reads, eliminating full-frame `Vec<f32>` and `to_rgb8()`/`to_rgba8()` copies. Rename the Tauri bundle identifier from `com.rustmatte.app` to `io.github.yehudaaadev.rustmatte`.
- Status: accepted
- Reason: Cuts 24 MP peak working set by ~1.17 GB (Quality `3,352.68 MB` -> `2,185.15 MB`; Fast `1,660.08 MB` -> `492.68 MB`) and cuts postprocessing time ~2x while matching full-frame math within `1.2e-5` `f32` precision (`<= 1` LSB in 8-bit PNG). Reverse-DNS `io.github.yehudaaadev.rustmatte` resolves macOS `.app` bundle warnings; `dirs::data_local_dir()` model cache is unaffected.
- Alternatives considered: Auto-downscaling large images silently (changes output resolution without consent), `f16` CPU buffers (adds conversion overhead).

### D-028: Compile-Time Dev-URL Guard in Release Desktop Builds and Frontend Startup Verification Signal
- Date: 2026-11-25
- Decision: Keep `default = []` and declare optional `custom-protocol = ["tauri/custom-protocol"]` in `crates/app/src-tauri/Cargo.toml` (preserving `npm run tauri dev` live-reload behavior), add a compile-time `#[cfg(all(not(debug_assertions), dev, not(test)))] compile_error!(...)` guard plus binary `RUSTMATTE_BUILD_MODE` marker in `crates/app/src-tauri/src/lib.rs`, add `notify_frontend_ready` writing `ui_ready mode=... origin=...` to `$APPCACHE/startup.log` (no file paths or user data), and verify `RUSTMATTE_BUILD_MODE=custom-protocol` across all three OS targets in `.github/workflows/release.yml`.
- Status: accepted
- Reason: In pinned `tauri = "=2.12.7"`, `is_dev()` checks `!cfg!(feature = "custom-protocol")`, so plain `cargo build --release -p rustmatte-app` compiled `http://localhost:1420` into the binary and produced WebView2 `ERR_CONNECTION_REFUSED` while appearing alive via process-level checks. Putting `custom-protocol` in `default` would disable `is_dev()` during `npm run tauri dev`, so a compile-time release guard + CI marker check + real UI startup log is safer and unambiguous.
- Alternatives considered: Making `custom-protocol` a default Cargo feature (breaks `npm run tauri dev` `devUrl` loading because Tauri v2 CLI does not pass `--no-default-features` automatically on `tauri dev`), keeping undocumented `cargo build --release` hazard.

### D-029: Cutout-First Comparison Default, Display-Only Path Formatting, and Structured Cross-Layer Localization
- Date: 2026-11-25
- Decision: Default comparison preview to cutout-only (`sliderPos = 0`) whenever a photo finishes or is selected, keeping user-adjusted split position remembered within the session via a `"Compare with original"` toolbar toggle and `C` keyboard shortcut; strip Windows extended-length prefixes (`\\?\` / `\\?\UNC\`) for UI display only while retaining canonical `PathBuf` internally; replace Rust-formatted English banners/warnings/rejection reasons and dialog titles/filters with typed message codes rendered reactively in `en` and natural `id`; and count only saveable finished cutouts (`fullCutoutPath` present) in `Save all (N)`. Keep `device: "auto"` untouched pending explicit owner confirmation on whether to revert desktop default to `"cpu"` per `D-017`/`D-022`.
- Status: accepted
- Reason: Showing the finished cutout first matches user expectation immediately after processing, structured message codes allow live EN/ID switching on active banners without stale frozen strings, and display-only prefix stripping prevents confusing `\\?\C:\...` banners without breaking canonical path checks.
- Alternatives considered: Stripping `\\?\` internally (breaks long Windows path canonical equality checks), leaving `statusNotice` as a pre-formatted string (breaks live language switches).

### D-030: Align Desktop Default Execution Provider with D-017/D-022 (`cpu`)
- Date: 2026-11-25
- Decision: Set `AppSettings::default().device` and frontend initial `selectedDevice` to `"cpu"` (with `CPU only` listed first in the selector), matching `D-017`, `D-022`, `rustmatte-core`, and `rustmatte-cli`.
- Status: accepted
- Reason: Shipped CI/release binaries compile CPU-only (`default = []`, without `directml` or `coreml` features), and DirectML can encounter VRAM OOM (`8007000E`), minor floating-point divergence, or driver issues when enabled without explicit opt-in.
- Alternatives considered: Keeping `"auto"` default in the UI (misleads users when release binaries compile CPU-only and risks driver/VRAM surprises on custom GPU builds).

### D-031: Release `models-v1` Verification, Binary-Entrypoint Release Guard, Visual Seam Sign-Off, and Ubuntu 24.04 Release Runner
- Date: 2026-11-25
- Decision: (1) Publish `birefnet_lite_512.onnx` and `u2netp.onnx` under GitHub Release `models-v1` (verified public `HTTP 200` with exact manifest sizes and SHA-256) and restore `models-v1` as `source_urls[0]` with `huggingface.co` as automatic fallback (`D-019`), while displaying only the read-only CPU processing line in the desktop UI (`settings.rs` migrates saved `"auto"` to `"cpu"`). (2) Place the `#[cfg(all(not(debug_assertions), dev, not(test)))] compile_error!(...)` guard in `crates/app/src-tauri/src/main.rs` instead of `lib.rs` so `cargo test --release --workspace` passes while `cargo build --release --workspace` / `npx tauri build` still enforces `custom-protocol`. (3) Update `.github/workflows/release.yml` to locate the bundled macOS executable via `*/Contents/MacOS/*` (`RustMatte`) and run Linux release builds on `ubuntu-24.04`.
- Status: accepted
- Reason: Once `models-v1` was published and verified publicly without authentication, restoring it as primary aligns the app with `README.md` and `D-019` while keeping HuggingFace as fallback. Moving `compile_error!` to `main.rs` unblocks `cargo test --release --workspace`. `RustMatte.app` names its executable after `productName` (`RustMatte`), and prebuilt `ort = "=2.0.0-rc.15"` static Linux binaries reference `__isoc23_strtoull` / GCC 13+ `libstdc++` symbols unavailable on `ubuntu-22.04` (`glibc 2.35`). Empirical 24-pair regression check (`207ef8d` vs `HEAD`) confirmed `MaxA = 1`, `%>2 = 0.00%`, identical 128-row seam behavior on `large_24mp.jpg`, and 100%-zoom visual inspection (`y=1280`, `y=1408`, `y=3968` seams plus saturated `#00c840` green and `#145adc` blue composites on `rambut1`, `hewan1`, `baju1`, `orang1`) confirmed zero horizontal band seams and zero green fringe halos on Quality tier.
- Alternatives considered: Leaving `models-v1` uncreated with HuggingFace primary (diverges from README), compiling ONNX Runtime from source on `ubuntu-22.04` (high CI build time and complexity).

### D-032: RGB Color Guided Filter, 6-Pass Banded Defringing, Desktop Model/Stale Tracking, and Candidate Model Benchmark
- Date: 2026-11-25
- Decision: (1) Upgrade `refine_mask_guided` in `crates/core/src/refine.rs` to a banded (`GUIDED_BAND_HEIGHT = 128`) 3-channel RGB Color Guided Filter with band early-exit and low-confidence smear haze suppression (`q <= 0.06 -> 0`, soft fade `0.06..0.14`). (2) Upgrade `apply_mask_with_refinement` to a banded 6-pass 3x3 wavefront solid-foreground (`alpha >= 235`) color propagation with stronger decontamination (`w_fg = ((235 - alpha) / 75).clamp(0, 1)`). (3) Emit active `tier`, `refine_level`, and `max_side` on `JobProgressEvent`, clear stale item preview/timing fields in `startJob`, display the processed model/refinement in `stats-bar`, and show a localized stale-settings warning banner when options change after processing. (4) Keep `BiRefNet Lite 512` + `U-2-Netp` active in `crates/core/src/model.rs` while presenting empirical benchmark data and `Downloads` comparisons for `BEN2 FP32` (`Pezhgorski/BEN2-FP32-ONNX`, Apache-2.0 / upstream `PramaLLC/BEN2` MIT, `422,457,868` bytes, `~13–15.5s` avg CPU inference on `test4`, `2.60 GB` WS / `2.76 GB` on 24 MP) vs `InSPyReNet 1024 FP32` (`12.7s`, blurry ghosts) and `InSPyReNet 384 Fast` (`1.14s`, `731 MB` WS) pending owner model selection approval.
- Status: accepted (pipeline & UI fixes); `BEN2 FP32` deferred to `v1.1` per `D-033` / `PRD_V2.md`
- Reason: Eliminates yellow/dark background halos along isoluminant edges (e.g., `orang2.jpg`) and prevents accidental saving of old-model outputs under changed settings without breaking 24 MP flat memory limits or changing shipped model weights without explicit owner sign-off.
- Alternatives considered: Keeping luminance-only guided filter and `r_search = 2` defringing (leaves visible yellow/dark edge outlines), switching `SPEC_QUALITY` to `BEN2 FP32` automatically without owner review of the `3.0s -> 15.5s` latency and `183 MB -> 403 MB` download trade-off (violates Ask-First rule).

### D-033: Adopt PRD v2 Scope (`PRD_V2.md`) and Defer BEN2 to v1.1
- Date: 2026-11-26
- Decision: Accept `PRD_V2.md` (`Status: accepted`) continuing `docs/PRD.md`: lock v1.0 profiles to **Cepat / Fast** (`u2netp`) and **Seimbang / Balanced** (`birefnet_lite_512`), defer `BEN2` ("Maximum") to `v1.1` under `PRD_V2.md` Section 16 conditions (delete temporary `ben2_fp32.onnx` from scratch), and schedule Phases `5.0`–`5D` covering `D-032` close-out, model manifest + resumable downloader + disk-space check + RAM detection + recommendation engine (Phase 5A), mandatory 5-step bilingual guided setup wizard (Phase 5B), Settings + model management + allow-listed GitHub Issues feedback link + per-photo retry with another model (Phase 5C), and visual design system polish (Phase 5D).
- Status: accepted
- Reason: Gives first-time users a zero-documentation offline onboarding path, prevents OOM surprises on low-RAM machines via local RAM detection and disk checks, and avoids inflating `v1.0` download sizes (`403 MB`) or CPU latencies (`14–19s`) before `v1.0` ships.
- Alternatives considered: Adopting `BEN2 FP32` into `v1.0` immediately (exceeds `2.5 GB` 24 MP RAM target at `2.76 GB` and increases inference latency ~4–5x), skipping the guided setup wizard (leaves first-time users uncertain which model fits their hardware and photo mix).

### D-034: Phase 5.0 Close-Out Audit of D-032 Refinement, Band Seams, Haze Suppression, and 24 MP Memory
- Date: 2026-11-26
- Decision: (1) Align `refine_mask_guided` foreground early-exit threshold from `m < 242` (`0.9490`) to `m < 243` (`243/255 = 0.9529 >= 0.95`) so early-exit bands match `p_val >= 0.95`. (2) Retain `q <= 0.06 -> 0` and soft fade `0.06 < q < 0.14` after empirical hair/whisker verification on `rambut1`, `rambut2`, `hewan1`, and `hewan2` (`0.00%` loss of `raw > 36` pixels, `0–42` pixels across `0.43M–1.57M` px images, while suppressing `79%–94%` of `1..15` background smear haze and preserving fine cat whiskers and flyaway hair tips). (3) Verify 128-row RGB Color Guided Filter full-frame parity (`max_diff <= 1` LSB across `64x421` multi-band test) and re-measure fresh single-process 24 MP (`large_24mp.jpg`, `6000x4000`, `--refine standard`, Windows 11 Pro i5-10400 16 GB release) peak Working Set at **`2,191.39 MB`** (`11.698 s` wall) for Balanced and **`498.96 MB`** (`4.306 s` wall) for Fast, meeting `PRD_V2.md` Section 9 targets (`<= ~2.5 GB` and `<= ~1.0 GB`).
- Status: accepted
- Reason: Closes all technical carry-over checks on the `D-032` refinement rewrite before starting Phase 5A manifest and downloader architecture work.
- Alternatives considered: Lowering or removing `q <= 0.06` suppression (re-introduces faint smear halos along hair/fur edges without meaningful whisker recovery).

### D-035: Phase 5A RAM/Disk Probing (`sysinfo`), Manifest/Recommender, and Resumable Downloader
- Date: 2026-11-26
- Decision: (1) Adopt `sysinfo = "=0.40.4"` (`default-features = false, features = ["system", "disk"]`, `MIT` license, registered in `THIRD_PARTY_LICENSES.md`) in `crates/core` for cross-platform `available_memory()` and disk `available_space()` probing without network access. (2) Keep `LOW_RAM_THRESHOLD_MB = 3072` (`3 GiB`) and `MID_RAM_THRESHOLD_MB = 5120` (`5 GiB`) unchanged after validating against the Phase 5.0 24 MP Balanced measurement (`2,191.39 MB` Peak Working Set / `2,571.77 MB` Peak Commit). (3) Implement typed static manifest validation (`crates/core/src/manifest.rs`), pure recommendation logic (`crates/core/src/recommend.rs`), `size + 10%` disk checks, HTTP `Range` resume via `.part` + `.part.meta.json` with full-file SHA-256 verification before atomic rename (`crates/core/src/download.rs`), and `rustmatte models list|download|delete|verify` (`crates/cli/src/main.rs`).
- Status: accepted
- Reason: `sysinfo` (`0.40.4`) reads actual available memory across Windows/macOS/Linux under an `MIT` license already permitted by `deny.toml`, supports disk free-space probing in the same single dependency with `network`/`component`/`gpu`/`user` disabled, and avoids `systemstat` (`Unlicense` outside `deny.toml` allow-list, reads `MemFree` on Linux) and `sys-info` (requires C compiler via `cc`, less active maintenance).
- Alternatives considered: `sys-info = "0.9.1"` (requires `cc` C build step and lacks per-path disk mount matching), `systemstat = "0.2.8"` (`Unlicense` not in `deny.toml`), adding a separate `toml` parser crate for manifest loading (unnecessary dependency when static typed entries satisfy §7.1 validation).

### D-036: Phase 5B Mandatory 5-Step Guided Setup Wizard and Non-Persistent Privacy Boundary
- Date: 2026-11-26
- Decision: Replace the single-screen `firstRunModal` with the mandatory 5-step bilingual setup wizard (`crates/app/src/lib/wizard.ts` + `SetupWizard.svelte`) backed by `get_manifest_models`, `recommend_setup_model`, `cancel_model_download`, and `delete_partial_model_download` in `crates/app/src-tauri/src/lib.rs`, plus `wizard_completed` / `wizard_version` in `settings.rs`. Wizard answers (`usage`, `photo_type`) and `available_ram_mb` remain strictly in-memory for the session and are never persisted or transmitted.
- Status: accepted
- Reason: Enforces `PRD_V2.md` §4 & §7.5–7.6 (no skip button, restarts from Step 1 if closed mid-way, completes only after a verified model is installed, exposes measured model cards and offline SHA-256 copyable import instructions), while delegating `system_ram_mb()` to `rustmatte_core::detect_memory_info()` so RAM probing is maintained in one place.
- Alternatives considered: Storing wizard answers in `settings.json` (rejected by `PRD_V2.md` §4.10 privacy boundary), keeping the old skip-capable first-run modal alongside the wizard (creates inconsistent onboarding).

### D-037: Phase 5C Settings Modal, Allow-Listed Feedback Link, and Session-Scoped Model Retry
- Date: 2026-11-26
- Decision: Add a dedicated Settings modal (`SettingsModal.svelte`) with model management (`verify_cached_model`, `delete_cached_model_cmd` evicting `SessionCache` before deletion, re-run wizard, download/import), collapsed Advanced controls, allow-listed feedback URL launcher (`open_feedback_url` opening `https://github.com/yehudaaadev/RustMatte/issues/new/choose` via OS default handler without `tauri-plugin-shell` or `tauri-plugin-opener`, validated by `validate_feedback_url`), and per-photo `retry_single_with_model` storing session-scoped `resultsByTier` in `queue.ts` for side-by-side and active-result switching.
- Status: accepted
- Reason: Satisfies `PRD_V2.md` §7.7–7.9 and §9 security constraints (no new plugins or capabilities in `capabilities/default.json`), preserves batch queue results when retrying a single photo, and prevents stale ORT file handles on Windows when deleting cached weights.
- Alternatives considered: Adding `tauri-plugin-opener` (unnecessary capability expansion forbidden by `PRD_V2.md` §7.8/§9), overwriting `QueueItem` previews on retry without `resultsByTier` (prevents side-by-side comparison of Fast vs Balanced).

### D-038: Phase 5D Visual Polish, WCAG AA Tokens, and Collapsed Advanced Controls
- Date: 2026-11-26
- Decision: Adopt unified semantic design tokens (`crates/app/src/app.css`), WCAG AA compliant Light/Dark contrast pairings (`wcag_check.py`), collapsed Advanced controls on main screen, inline SVG empty state dropzone, active-model indicator card, and non-color status glyphs (`PRD_V2.md` §8 & §7.10).
- Status: accepted
- Reason: Enforces strict WCAG AA contrast (minimum 4.5:1 text/control contrast; tuned Light `--warning` to `#945F0F` achieving 5.02:1 / 5.38:1 and Dark `--accent-text` to `#15181D` achieving 6.29:1), eliminates CSS duplication across modal components, provides zero-clutter empty dropzone, hides technical settings behind collapsed `<details class="advanced-panel">` to keep the main window clean for non-technical users, and supports `@media (prefers-reduced-motion: reduce)` and `@media (forced-colors: active)`.
- Alternatives considered: Using Tailwind CSS (adds build dependencies and runtime complexity; rejected per `PRD_V2.md` §8.3 / D-011), leaving duplicate styles in Svelte components (creates style drift and inconsistent radii/spacing).

### D-039: v1.2.0 Release Numbering, No Split, GPU Off by Default
- Date: 2026-12-02
- Decision: Next feature release is `v1.2.0` (not `v1.1.1` and not below `1.1.0`). Do not split into multiple releases; `v1.2.0` contains only verified features. GPU execution providers are OFF by default in default/release builds, gated behind cargo feature `gpu`; runtime migrates `auto`/GPU device selections to `cpu` when GPU support is unavailable and returns a clear error on explicit GPU selection without the feature.
- Status: accepted
- Reason: Owner decisions recorded in release-gate session. `v1.1.0` tag exists but was never published; immutable tag requires a new version number for any different content. GPU-off-by-default reduces default binary/installer risk and keeps CPU as the verified baseline.
- Alternatives considered: Publish `v1.1.0` draft (rejected: tag/content mismatch and unresolved gates), split into hotfix + feature releases (rejected by owner), keep GPU compiled in default builds (rejected by owner for release safety).

### D-040: v1.2.x Hygiene Branch is Documentation-Only (No v1.2.1 Release Needed)
- Date: 2026-12-17
- Decision: Keep `hygiene-v1.2.1` strictly documentation-only and do not cut a `v1.2.1` release for these doc/provenance fixes. Defer dependency bumps (`serde_json 1.0.157` PR #14 et al.) and workflow config updates (`.github/dependabot.yml`, `.github/workflows/release.yml` CI guard tightening) to explicit owner merge/approval.
- Status: accepted
- Reason: Owner rule states a `v1.2.1` release is prepared only if there are code or dependency changes. When the owner merges Dependabot PR #14 (`serde_json 1.0.157`, fixing 3 RustSec advisories), a patch release (`v1.2.1`) or inclusion in the next feature release can be decided then.
- Alternatives considered: Bumping `serde_json` directly on `hygiene-v1.2.1` and cutting `v1.2.1` (rejected: duplicates open Dependabot PR #14 and exceeds read-only PR audit instructions).

### D-041: Phase B Export Options — Lossless WebP Only (Zero New Crates), Strict JPEG Validation, Straight-Alpha Compositing, Threshold 16
- Date: 2026-12-17
- Decision: Implement post-pipeline export in `crates/core/src/export.rs` using pinned `image 0.25.10` with zero new dependencies: PNG (lossless), JPEG (lossy `quality 1..=100`, default `90`), and WebP (lossless VP8L only via `image-webp 0.2.4`). Reject `JPEG + transparent` and `--quality` on PNG/WebP with friendly typed errors. Use default crop alpha threshold `16` (`alpha > 16`, matching `refine_mask_guided`'s `0.06` haze floor), straight-alpha Porter-Duff Source-Over compositing on defringed RGB, crop-before-composite to avoid full-size copies, and strip EXIF/ICC metadata by default without color-space conversion.
- Status: accepted
- Reason: Owner requires no new dependencies without approval (especially C libraries like `libwebp`). Explicit rejection of `JPEG + transparent` avoids silent background surprises. Threshold `16` ignores residual low-alpha haze while keeping fine hair strands. Straight-alpha compositing preserves defringed edge colors without dark/light fringes.
- Alternatives considered: Adding `webp` / `libwebp-sys` C dependency for lossy WebP (deferred pending owner decision); silently defaulting JPEG transparency to white (rejected for CLI clarity; Desktop UI auto-switches to solid color when JPEG is chosen while backend still validates).

---

## Superseded Decisions

### D-009: Default AI Model Selection (RMBG-2.0)
- Date: 2026-11-24
- Decision: Select RMBG-2.0 as default model.
- Status: superseded by D-013.
- Reason: Superseded because CC BY-NC 4.0 license forbids commercial use by target users, and ONNX sizes were significantly underestimated.

### D-010: Project License (PolyForm Noncommercial)
- Date: 2026-11-24
- Decision: Adopt PolyForm Noncommercial License 1.0.0.
- Status: superseded by D-014.
- Reason: Superseded because PolyForm is not open source and forbids business use by sellers and photographers.
