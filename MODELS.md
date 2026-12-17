# RustMatte Model Attribution and Licenses

RustMatte uses offline neural network weights for image matting and background removal.
Weights are downloaded on demand on first run with user consent and cached locally.

## Quality Tier: BiRefNet Lite 512

- Model Architecture: BiRefNet Lite (Bilateral Reference Network)
- Export Variant: 512x512 FP32 ONNX
- Author / Repository: ZhengPeng7 (https://github.com/ZhengPeng7/BiRefNet)
- Export Source: studioludens/birefnet-lite-512 on HuggingFace
- Expected File Size: 191,877,254 bytes
- Pinned SHA-256: `1cb0fb360dadd15af77c639085d77a9df67db0c64315560c3de005f676345ac2`
- Weight License: MIT License (Copyright (c) 2024 ZhengPeng7)
- Dataset Provenance: DIS5K, DUTS, HRSOD, COD10K, and UHRSD.
- Dataset Terms Notice: Training datasets (such as DIS5K and DUTS) include academic/research non-commercial clauses. Model weights were published under the MIT license by the author. Whether training data terms restrict downstream model weights is legally unsettled across jurisdictions; this notice is informational and does not constitute legal advice.

## Fast Tier: U-2-Netp

- Model Architecture: U-2-Netp (Lightweight Salient Object Detection)
- Export Variant: 320x320 FP32 ONNX
- Author / Repository: Xuebin Qin (https://github.com/xuebinqin/U-2-Net)
- Export Source: edgetools/u2netp on HuggingFace
- Expected File Size: 4,574,861 bytes
- Pinned SHA-256: `309c8469258dda742793dce0ebea8e6dd393174f89934733ecc8b14c76f4ddd8`
- Weight License: Apache License 2.0 (Copyright (c) 2020 Xuebin Qin)
- Dataset Provenance: DUTS (DUTS-TR).
- Dataset Terms Notice: DUTS training dataset specifies non-commercial academic research use. Model code and weights were published under Apache-2.0 by the author. Subject to the same legal uncertainty noted above.

## Maximum Tier: BEN2 Base FP32 — **Hidden (not available in any release)**

> **Status: `Hidden`.** This tier is implemented in the code on `main` but is **not offered for download, import, or selection** in the desktop app or the CLI. It is excluded from the setup wizard, the settings model list and dropdown, `rustmatte models list` / `verify`, and online acquisition. The tier stays hidden until the conditions in `PRD_V2.md` §16 are recorded and its download source is public and hash-verified (see [docs/V1.1_RELEASE_GATES.md](docs/V1.1_RELEASE_GATES.md) → *Gate G-3*).

- Model Architecture: BEN2 Base (Background Erase Network 2)
- Export Variant: 1024x1024 FP32 ONNX
- Upstream Author / Repository: PramaLLC (https://github.com/PramaLLC/BEN2, https://huggingface.co/PramaLLC/BEN2)
- Export Source: Pezhgorski/BEN2-FP32-ONNX on HuggingFace (FP32 conversion of `onnx-community/BEN2-ONNX`)
- Expected File Size: 422,457,868 bytes (matches the `usedStorage` reported by the HuggingFace repository metadata API, checked 2026-11-27)
- Pinned SHA-256: `9a8145c1c7ab73fcb265cb5feaab16e0a8c1986265e1a301cf0edd95103b99c9` — verified locally against a fresh 422,457,868-byte download on 2026-12-04 (Gate G-3); tier remains `Hidden` pending first-party hosting decision and post-`D-032` CPU/RAM re-measurement.
- Weight License: MIT (upstream BEN2 Base) / Apache-2.0 (`Pezhgorski/BEN2-FP32-ONNX`)
- Dataset Provenance: DIS5K plus a 22K proprietary segmentation dataset.
- Dataset Terms Notice: DIS5K specifies academic/research non-commercial terms. Upstream BEN2 Base weights are published under the MIT license. Subject to the same legal uncertainty noted above.
- Measured Time / RAM: **UNVERIFIED.** `PRD_V2.md` §16(d) records earlier figures of roughly `14–19 s` per photo and `2.6–2.8 GB` RAM on the reference PC, taken **before** the `D-032` RGB color-guided refine code landed. §16(d) requires re-measurement with the final refine code before this tier may be presented with performance numbers.
- Distribution Host: the `models-v1` GitHub Release carries only `birefnet_lite_512.onnx` and `u2netp.onnx`; there is **no RustMatte-hosted BEN2 asset**, so the only configured source is the third-party HuggingFace URL.
