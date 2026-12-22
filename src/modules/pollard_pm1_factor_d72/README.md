# Pollard p Minus One Smooth-Order Integer Factor Finder (`pollard_pm1_factor_d72`)

> Category: **Number Theory** | Language: **Rust 2021**

## Overview

Attempts to extract a nontrivial factor of an odd integer n by iterating a = a^j mod n for j = 2..=bound and testing gcd(a - 1, n), which succeeds when a prime factor p of n has a smooth p - 1 dividing the staged exponent.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(bound * log n) modular exponentiation and gcd stages` |
| **Space Complexity** | `O(1) modular accumulators` |

## Mathematical & Safety Invariants

- Any returned factor is strictly between 1 and n and divides n exactly.
- Even inputs return the factor 2 without any modular exponentiation steps.
- The number of stages never exceeds the requested bound and results are deterministic.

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
