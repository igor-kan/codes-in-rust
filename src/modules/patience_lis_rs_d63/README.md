# Patience Pile Longest Increasing Subsequence Reconstructor (`patience_lis_rs_d63`)

> Category: **Sequence Algorithms** | Language: **Rust 2021**

## Overview

Builds a longest strictly increasing subsequence by maintaining patience piles of candidate tail indices and reconstructing one optimal chain from predecessor links.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n log n) pile placement with binary search over tail indices` |
| **Space Complexity** | `O(n) predecessor links plus pile tops` |

## Mathematical & Safety Invariants

- Reconstructed indices are strictly increasing in both position and value.
- The returned length equals the dynamic-programming optimum.
- Every element is processed exactly once without removing prior pile history.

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
