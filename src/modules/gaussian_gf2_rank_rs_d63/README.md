# GF(2) Row-Echelon Rank and Row-Space Solver (`gaussian_gf2_rank_rs_d63`)

> Category: **Linear Algebra** | Language: **Rust 2021**

## Overview

Performs Gaussian elimination over the two-element field on xor-packed 64-bit rows, reporting the rank, pivot columns, and membership of vectors in the row space.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(rows * cols^2) bitwise elimination with 64-bit packed rows` |
| **Space Complexity** | `O(rows) packed row words` |

## Mathematical & Safety Invariants

- The rank never exceeds the smaller of the row and column counts.
- Row permutation leaves the rank and row space unchanged.
- Row-space membership is invariant under the chosen elimination order.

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
