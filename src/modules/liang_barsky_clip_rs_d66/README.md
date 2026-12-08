# Liang-Barsky Parametric Line Clipper (`liang_barsky_clip_rs_d66`)

> Category: **Computational Geometry** | Language: **Rust 2021**

## Overview

Clips a line segment against an axis-aligned rectangle by intersecting the segment parameter interval with four half-plane constraints, returning the trimmed endpoints or reporting that the segment misses the rectangle entirely.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(1) four half-plane parametric interval intersections per segment` |
| **Space Complexity** | `O(1) scalar state for the clip parameters` |

## Mathematical & Safety Invariants

- Every returned endpoint lies inside the closed clipping rectangle.
- The returned endpoints remain collinear with the input segment and preserve its direction.
- The clipper reports a miss exactly when the segment parameter interval has no intersection with the rectangle.

## Module Architecture

| File | Lifecycle Role |
| :--- | :--- |
| `types.rs` | Stage 01 |
| `errors.rs` | Stage 02 |
| `interface.rs` | Stage 03 |
| `core.rs` | Stage 04 |
| `validation.rs` | Stage 05 |
| `fast_path.rs` | Stage 06 |
| `concurrent.rs` | Stage 07 |
| `invariants.rs` | Stage 08 |
| `unit_tests.rs` | Stage 09 |
| `property_tests.rs` | Stage 10 |
| `benchmark.rs` | Stage 11 |
| `README.md` | Stage 12 |

## Verification & Execution Example

```text
rustc --edition 2021 --test unit_tests.rs -o unit_bin && ./unit_bin
```

---
© 2026 Igor Kan
