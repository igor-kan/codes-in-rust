# Karatsuba Recursive Big-Integer Multiplier (`karatsuba_bigint_mul_rs_d64`)

> Category: **Arbitrary Precision Arithmetic** | Language: **Rust 2021**

## Overview

Multiplies arbitrary-size non-negative integers held as little-endian base-10^9 digits using Karatsuba three-product splitting, exact recursive carries, and a schoolbook base case, plus decimal parsing and formatting helpers.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n^log2(3)) recursive digit multiplication with an O(n^2) schoolbook cutoff` |
| **Space Complexity** | `O(n) digit buffers per recursion level` |

## Mathematical & Safety Invariants

- Karatsuba products equal schoolbook products for every tested digit vector.
- Decimal formatting followed by parsing restores the canonical digit vector.
- Multiplication is commutative on canonical digit buffers.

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
