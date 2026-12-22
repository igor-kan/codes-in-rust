# Ryser Inclusion-Exclusion Matrix Permanent Computator (`ryser_permanent_d72`)

> Category: **Combinatorial Linear Algebra** | Language: **Rust 2021**

## Overview

Computes the permanent of a square integer matrix with Ryser's formula by summing signed products of row sums over all nonempty column subsets and finalizing the sign with (-1)^n.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n * 2^n) subset enumeration with row-sum products` |
| **Space Complexity** | `O(n^2) matrix storage and O(1) accumulator state` |

## Mathematical & Safety Invariants

- The permanent of the empty 0x0 matrix equals one.
- The permanent of the identity matrix equals one for every dimension.
- The permanent of an n x n all-ones matrix equals n factorial.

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
