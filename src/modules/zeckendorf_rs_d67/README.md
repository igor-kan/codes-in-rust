# Zeckendorf Greedy Fibonacci Numeral Engine (`zeckendorf_rs_d67`)

> Category: **Combinatorics** | Language: **Rust 2021**

## Overview

Builds the ascending Fibonacci table and represents every non-negative integer as a sum of pairwise non-consecutive Fibonacci numbers by subtracting the largest usable term at each step, exposing the ascending index vector and the reconstructed total.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log n) Fibonacci table construction plus one greedy scan per query` |
| **Space Complexity** | `O(log n) Fibonacci values and digit buffer` |

## Mathematical & Safety Invariants

- The chosen Fibonacci indices are pairwise non-consecutive.
- The sum of the chosen Fibonacci values recovers the input integer exactly.
- The representation of zero is the empty index vector with total zero.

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
