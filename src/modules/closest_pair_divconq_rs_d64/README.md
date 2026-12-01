# Divide-and-Conquer Closest Pair of Points (`closest_pair_divconq_rs_d64`)

> Category: **Computational Geometry** | Language: **Rust 2021**

## Overview

Finds the closest pair among planar integer points by recursively solving the left and right halves, merging y-order, and scanning only the vertical strip whose horizontal gap can still beat the incumbent distance.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n log n) recursive splitting with an O(n) y-sorted strip scan` |
| **Space Complexity** | `O(n log n) transient merge buffers across recursion` |

## Mathematical & Safety Invariants

- The returned squared distance equals the brute-force minimum.
- Returned point indices are distinct and within the input slice.
- Translating every point by the same vector leaves the distance unchanged.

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
