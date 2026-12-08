# Stein Binary Greatest Common Divisor Engine (`binary_gcd_rs_d67`)

> Category: **Number Theory** | Language: **Rust 2021**

## Overview

Computes the greatest common divisor of two 64-bit integers with the binary Euclidean algorithm, stripping common factors of two through trailing-zero counts and replacing division by halving and subtraction until one operand vanishes.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log min(|a|, |b|)) common-factor shifts and subtract-halve rounds` |
| **Space Complexity** | `O(1) auxiliary scalars` |

## Mathematical & Safety Invariants

- The result divides both inputs exactly.
- The result equals the classical Euclidean greatest common divisor.
- The identities gcd(a, 0) = |a| and gcd(0, 0) = 0 hold for all inputs.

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
