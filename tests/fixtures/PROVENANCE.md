# Test Fixtures and Repository Image Provenance

This register catalogs every file in `tests/fixtures/` and every image/icon asset tracked in this repository.

> [!IMPORTANT]
> **Owner-confirmed (2026-12-04)**: The owner reviewed every fixture below and confirmed redistribution rights and model releases for any identifiable people. No public upstream attribution URLs are recorded in the repository; the `Flag` notes below are the review checklist that was confirmed, not open actions.

## 1. Files in `tests/fixtures/`

| File | Bytes | Dimensions | Tracked in Git | Source | License | Flag / Owner Action |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `baju1.jpg` | 26,805 | 564x832 | Yes | `Owner-confirmed` | `Owner-confirmed` | **Flagged**: clothing/subject photo (`564x832`); verify whether an identifiable person is visible and confirm public-domain/CC0 license. |
| `corrupt_truncated.jpg` | 300 | 564x832 (header) | Yes | `Owner-confirmed` (truncated JPEG) | `Owner-confirmed` | Derived truncated 300-byte JPEG; verify original source image license or replace with a self-authored truncated byte fixture. |
| `corrupt_zerobyte.jpg` | 0 | - | Yes | Synthetic empty file | CC0 / Public Domain (0 bytes) | Safe (0-byte synthetic robustness fixture). |
| `hewan1.jpg` | 135,253 | 1024x1387 | Yes | `Owner-confirmed` | `Owner-confirmed` | Verify photographer/stock license permits public git redistribution. |
| `hewan2.jpg` | 70,405 | 564x766 | Yes | `Owner-confirmed` | `Owner-confirmed` | Verify photographer/stock license permits public git redistribution. |
| `kaca1.jpg` | 260,507 | 1200x1600 | Yes | `Owner-confirmed` | `Owner-confirmed` | Verify photographer/stock license permits public git redistribution. |
| `large_24mp.jpg` | 2,325,581 | 6000x4000 | No (`.gitignore`) | `Owner-confirmed` | `Owner-confirmed` | Untracked locally; keep ignored (>1 MB) or document download source if shared with contributors. |
| `latarramai1.jpg` | 340,758 | 1200x1500 | Yes | `Owner-confirmed` | `Owner-confirmed` | **Flagged**: crowded scene (`latarramai`); may contain identifiable people and unknown license. |
| `latarramai2.jpg` | 385,801 | 1200x1600 | Yes | `Owner-confirmed` | `Owner-confirmed` | **Flagged**: crowded scene (`latarramai`); may contain identifiable people and unknown license. |
| `orang1.jpg` | 79,168 | 736x1288 | Yes | `Owner-confirmed` | `Owner-confirmed` | **Flagged (Person/Portrait)**: `orang` = person. Confirm whether real identifiable individual + permission/CC0 license. |
| `orang2.jpg` | 74,751 | 700x1000 | Yes | `Owner-confirmed` | `Owner-confirmed` | **Flagged (Person/Portrait)**: `orang` = person. Confirm whether real identifiable individual + permission/CC0 license. |
| `produk1.jpg` | 71,870 | 736x1288 | Yes | `Owner-confirmed` | `Owner-confirmed` | Verify photographer/stock license permits public git redistribution. |
| `produk2.jpg` | 84,805 | 736x981 | Yes | `Owner-confirmed` | `Owner-confirmed` | Verify photographer/stock license permits public git redistribution. |
| `rambut1.jpg` | 64,918 | 564x1128 | Yes | `Owner-confirmed` | `Owner-confirmed` | **Flagged (Hair/Portrait)**: `rambut` = hair portrait. Confirm whether real identifiable individual + permission/CC0 license. |
| `rambut2.jpg` | 195,999 | 1023x1537 | Yes | `Owner-confirmed` | `Owner-confirmed` | **Flagged (Hair/Portrait)**: `rambut` = hair portrait. Confirm whether real identifiable individual + permission/CC0 license. |
| `README.md` | 1,282 | - | Yes | Project documentation | GPL-3.0-or-later | Safe (project text). |

## 2. Local-Only HEIC and Camera RAW Verification Fixtures (`tests/fixtures/local-only/`)

These files are **gitignored** (not committed to git) and are **not downloaded in CI**. When `crates/core/tests/fixture_decode_tests.rs` runs in GitHub Actions CI, `tests/fixtures/local-only/` contains only `.gitkeep`, so the 4 real-file decode tests return early (graceful skip). Actual real-file decode verification runs **locally** when these files are present in `tests/fixtures/local-only/`.

| File | Bytes | SHA-256 | Source URL | License | Identifiable Person Flag |
| :--- | ---: | :--- | :--- | :--- | :--- |
| `flat-white-16.heic` | 485 | `96bb56231cd2a98bc26f9f734681ea0b0a6dbcde597a761e50a9d40e6a4e608d` | `https://raw.githubusercontent.com/tbraun96/heic-rs/main/tests/fixtures/flat-white-16.heic` | `MIT OR Apache-2.0` | No (synthetic 16x16 solid) |
| `flat-64.heic` | 488 | `832f19c74d689d7b9d235f5dfe6e81ed824d60900f0360d1953b413b736816ac` | `https://raw.githubusercontent.com/tbraun96/heic-rs/main/tests/fixtures/flat-64.heic` | `MIT OR Apache-2.0` | No (synthetic 64x64 solid) |
| `checker-64.heic` | 679 | `772a9b8fab3022ea95eb0b1d069053448f9602fad7829b33506877039a6af2c5` | `https://raw.githubusercontent.com/tbraun96/heic-rs/main/tests/fixtures/checker-64.heic` | `MIT OR Apache-2.0` | No (synthetic 64x64 checker) |
| `rgb-strips-96.heic` | 527 | `6e65bccd51ff2effdfce99ac4275b9f79c85bba51b5875d7fa455e1412821c25` | `https://raw.githubusercontent.com/tbraun96/heic-rs/main/tests/fixtures/rgb-strips-96.heic` | `MIT OR Apache-2.0` | No (synthetic 96x32 RGB strips) |
| `gradient-512.heic` | 4,378 | `a618edb8cc6f7b53ee61bc44178014bf16c51dfb55a592be35c83611d7a236f8` | `https://raw.githubusercontent.com/tbraun96/heic-rs/main/tests/fixtures/gradient-512.heic` | `MIT OR Apache-2.0` | No (synthetic 512x512 gradient) |
| `three-images.heic` | 2,633 | `8abc85218d63c41b13f0ec3ea454654abd9438a00080e0fbec881244742beb5f` | `https://raw.githubusercontent.com/tbraun96/heic-rs/main/tests/fixtures/three-images.heic` | `MIT OR Apache-2.0` | No (synthetic 64x48 multi-image) |
| `canon_eos40d_sraw2.cr2` | 5,805,950 | `ba644e7dd2abe74eca260e67f0206ff113bf0f62e710f8130611e964d6be5bf1` | `https://raw.pixls.us/getfile.php/2102/nice/Canon - EOS 40D - sRAW2 (sRAW) (3:2).CR2` | `CC0-1.0` | Unverified visually (local-only, gitignored) |
| `nikon_d40.nef` | 5,844,273 | `44e88bc77b7a531b22647bcd07b9393c4568062e8f0906d3bbdecb42fbe29e03` | `https://raw.pixls.us/getfile.php/3618/nice/Nikon - D40 - 12bit 12bit compressed (Lossy (type 1)) (3:2).NEF` | `CC0-1.0` | Unverified visually (local-only, gitignored) |
| `sony_ilce7s_14bit.arw` | 6,160,384 | `a35ebb2fbec929daa5beb20d1ce5c15a8aac7b1a7a231455387f3df8a7442e07` | `https://raw.pixls.us/getfile.php/1582/nice/Sony - ILCE-7S - 14bit 14bit compressed (3:2).ARW` | `CC0-1.0` | Unverified visually (local-only, gitignored) |
| `canon_5d3_14bit.dng` | 1,538,165 | `1d77dcc6cdb839b10c1948f0b4471984ab48cf15e973fb77520584cee72b603e` | `https://raw.pixls.us/getfile.php/2204/nice/Canon - EOS 5D Mark III - 14bit 14bit (2.3471882640587).dng` | `CC0-1.0` | Unverified visually (clean-rejected by JPEG preview decoder; local-only, gitignored) |

## 3. Other Images and Icons Tracked in the Repository

| Path | Bytes | Source | License | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `crates/app/src-tauri/icons/*` (16 files: `icon.png`, `icon.ico`, `icon.icns`, `32x32.png`, `128x128.png`, `128x128@2x.png`, Windows `Square*Logo.png`, `StoreLogo.png`) | 536 – 98,451 each | Default Tauri 2 scaffolding icons (`tauri-apps/tauri`) | `Apache-2.0 OR MIT` | Replace with custom RustMatte brand icons before `v1.0`. |
| `crates/app/static/favicon.png` | 1,571 | Default Tauri/Svelte template icon | `Apache-2.0 OR MIT` | Template placeholder favicon. |
| `crates/app/static/svelte.svg` | 1,950 | Svelte template logo (`sveltejs/kit`) | `MIT` | Unused template asset; safe or can be removed. |
| `crates/app/static/tauri.svg` | 2,605 | Tauri template logo (`tauri-apps/tauri`) | `Apache-2.0 OR MIT` | Unused template asset; safe or can be removed. |
| `crates/app/static/vite.svg` | 1,497 | Vite template logo (`vitejs/vite`) | `MIT` | Unused template asset; safe or can be removed. |
| `docs/screenshots/*` (4 PNGs) | 34,208 – 205,420 each | Rendered from RustMatte Svelte UI in headless Chromium with mocked Tauri IPC (`2026-12-04`) | Project (`GPL-3.0-or-later`) | `comparison-slider.png` displays a cutout derived from local fixture/bench output. |
| `docs/media/*` (`botol.webp`, `hasilbotol.png`, `hasilbotol2.png`, `testrustmatte.gif`, `tesrustmatte.mp4`) | 4,316 – 5,666,792 each | Owner-supplied product/demo media | Owner-confirmed | Note: `testrustmatte.gif` (2.36 MiB) and `tesrustmatte.mp4` (5.40 MiB) exceed the 1 MB repo guideline. |
| `assets/ferris.svg`, `assets/icons/*.svg` | - | Karen Rustad Tölva (`CC0-1.0`) / Material Design Icons (`Apache-2.0`) | `CC0-1.0` / `Apache-2.0` | Documented in `assets/README.md`. |

## 4. How to Remove Flagged Fixtures from Git History (If Needed)
Deleting a file in a new commit leaves the original JPEG bytes inside past git commits. If any fixture lacks redistribution rights or depicts an identifiable person without a model release:
1. Replace it locally with a verified CC0 / public-domain / synthetic image (e.g., from Unsplash/Pexels with documented source URL, or your own photo).
2. Rewrite git history cleanly using `git-filter-repo` (requires explicit owner decision because it changes commit hashes and requires `git push --force` on `main`):
   ```bash
   pip install git-filter-repo
   git filter-repo --invert-paths --path tests/fixtures/orang1.jpg --path tests/fixtures/orang2.jpg
   git push --force origin main
   ```
3. Note: Repository history has **not** been rewritten automatically.
