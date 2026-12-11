# Extended Euclidean Bezout Coefficient Solver (`extended_gcd_rs_d69`)

> Category: **Number Theory** | Language: **Rust 2021**

## Overview

Computes the greatest common divisor of two integers together with a Bezout pair that reproduces it, by running the Euclidean remainder descent while carrying the two coefficient columns and normalising the terminating remainder to be non-negative.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log min(|a|, |b|)) iterative quotient descent` |
| **Space Complexity** | `O(1) auxiliary coefficient registers` |

## Mathematical & Safety Invariants

- The returned gcd is non-negative and divides both inputs.
- The Bezout identity a*x + b*y = gcd holds for every input pair.
- Two zero inputs return gcd zero with the identity coefficients one and zero.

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
