# RustMatte v1.1 Phase 1 Contract (RAW & HEIC/HEIF Support)

Agreed between `team-backend` and `team-frontend`.

## 1. Supported Image Extensions

Canonical extension list (case-insensitive ASCII):

```json
["jpg", "jpeg", "png", "webp", "bmp", "cr2", "nef", "arw", "dng", "heic", "heif"]
```

- Existing: `jpg`, `jpeg`, `png`, `webp`, `bmp`
- Camera RAW (Phase 1, embedded JPEG preview extraction via internal TIFF-IFD parser): `cr2`, `nef`, `arw`, `dng`
- Apple HEIC/HEIF (pure-Rust decode via `heic-rs` `0.1.5`): `heic`, `heif`

## 2. File Dialog, Drag-and-Drop, and UI Copy (Frontend)

- **File dialog filter** (`crates/app/src/routes/+page.svelte`, `browsePhotos()`): include all 11 canonical extensions in `filters`.
- **Drag-and-drop**: `onDragDropEvent` forwards paths to `addPathsToQueue`; format validation remains centralized in backend `expand_input_paths` / `validate_input_path`.
- **i18n labels** (`crates/app/src/lib/i18n.ts`, EN & ID): `dropSubtitle`, `rejectedReasonUnsupported`, and `errUnsupportedFix` list `JPG, JPEG, PNG, WebP, BMP, HEIC/HEIF, RAW (CR2, NEF, ARW, DNG)`.

## 3. Backend Decoding, Validation, Errors, and Warnings

- **No Tauri IPC schema changes**: existing commands and event payloads (`ItemWarning`, `RejectedInput`, error strings) remain unchanged.
- **Path validation** (`crates/app/src-tauri/src/validation.rs`):
  - `validate_input_path` and `expand_input_paths` accept all 11 canonical extensions (case-insensitive).
  - Unsupported extensions in `validate_input_path` return:
    `"Unsupported image format for '<filename>'. Supported: jpg, jpeg, png, webp, bmp, cr2, nef, arw, dng, heic, heif"`
  - Unsupported extensions in `expand_input_paths` return `RejectedInput` with `reason_code: "unsupported_format"` and updated supported list in `reason`.
- **Camera RAW decoding** (`crates/core/src/decode.rs`):
  - Parses TIFF-IFD structure internally (no new external crate) to locate and extract the largest embedded JPEG preview.
  - Applies EXIF orientation (from TIFF IFD0 orientation tag or embedded JPEG EXIF).
  - Missing/unextractable embedded JPEG preview or malformed TIFF structure returns `CoreError::ImageDecode`.
  - Truncated embedded JPEG preview (missing `0xFF 0xD9` EOI marker) emits `Warning::DamagedInput` (`code: "damaged_input"`).
- **HEIC/HEIF decoding** (`crates/core/src/decode.rs`):
  - Decodes via `heic-rs` (`0.1.5`), applies orientation transforms (`irot` / `imir` / EXIF), and converts to RGB/RGBA8 compatible with `DynamicImage`.
  - Corrupt or unsupported HEIC/HEIF streams return `CoreError::ImageDecode`.
- **Shared safety limits**:
  - `ZeroByteInput` (0-byte files), `MAX_IMAGE_DIMENSION` (`16384` px), `MAX_ALLOCATION_BYTES` (512 MB), and `max_side` downscaling apply uniformly across all 11 formats.
