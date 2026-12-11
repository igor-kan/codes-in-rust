# Lexicographic Next Permutation Stepper (`next_permutation_rs_d69`)

> Category: **Combinatorics** | Language: **Rust 2021**

## Overview

Produces the immediate lexicographic successor of a sequence by finding the rightmost ascent, swapping the pivot with the smallest larger suffix value, and reversing the descending suffix into ascending order.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n) pivot scan, suffix reversal, and successor swap` |
| **Space Complexity** | `O(n) copied output vector` |

## Mathematical & Safety Invariants

- The output is a permutation of the input multiset.
- The output is lexicographically greater than the input exactly when the change flag is true.
- A fully descending sequence reports no successor and is returned unchanged.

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
