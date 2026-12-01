# Continued Fraction Convergent Generator (`continued_fraction_convergent_rs_d64`)

> Category: **Number Theory** | Language: **Rust 2021**

## Overview

Converts a rational number to its canonical simple continued fraction with floor division, regenerates every convergent by the integer recurrence, and exposes the exact final rational value for round-trip verification.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log n) Euclidean term extraction plus O(k) convergent recurrence` |
| **Space Complexity** | `O(k) term and convergent buffers` |

## Mathematical & Safety Invariants

- The final convergent cross-multiplies back to the original rational.
- Consecutive convergent pairs have determinant plus or minus one.
- Every term after the first is a positive integer.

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
