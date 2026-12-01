# Bareiss Fraction-Free Integer Determinant (`bareiss_determinant_rs_d64`)

> Category: **Linear Algebra** | Language: **Rust 2021**

## Overview

Computes the exact determinant of an integer square matrix with the Bareiss fraction-free elimination scheme, tracking a sign flip on row pivoting and using the previous pivot as the exact divisor.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n^3) fraction-free elimination with exact integer division each step` |
| **Space Complexity** | `O(n^2) integer work matrix` |

## Mathematical & Safety Invariants

- The determinant of a singular integer matrix is exactly zero.
- Transposing the matrix leaves the determinant unchanged.
- Bareiss elimination matches recursive cofactor expansion for small orders.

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
