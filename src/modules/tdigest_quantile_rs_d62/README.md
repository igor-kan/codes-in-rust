# Merging t-Digest Quantile Sketch with Arcsine Scale (`tdigest_quantile_rs_d62`)

> Category: **Streaming Sketches** | Language: **Rust 2021**

## Overview

Accumulates a one-pass quantile sketch as weighted centroids, compressing them with the arcsine scale function so tails retain high resolution while the centroid count stays bounded.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(C log C) centroid sort per compression, O(C) quantile query` |
| **Space Complexity** | `O(compression) centroids` |

## Mathematical & Safety Invariants

- Every reported quantile lies within the observed minimum and maximum.
- Quantiles are nondecreasing in the requested probability.
- Merging two sketches preserves the total observation count.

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
