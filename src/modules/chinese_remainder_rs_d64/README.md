# Generalized Chinese Remainder Theorem Combiner (`chinese_remainder_rs_d64`)

> Category: **Number Theory** | Language: **Rust 2021**

## Overview

Combines arbitrary-length systems of congruences over pairwise-coprime positive moduli into a single residue modulo the product, using extended Euclid for modular inverses and canonical non-negative reduction.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(k log M) incremental extended-Euclid combination across k congruences` |
| **Space Complexity** | `O(1) accumulator state beyond the input slices` |

## Mathematical & Safety Invariants

- The combined residue satisfies every input congruence exactly.
- The combined residue lies in the half-open interval from zero to the product modulus.
- Non-coprime or empty systems are rejected with a typed error.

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
