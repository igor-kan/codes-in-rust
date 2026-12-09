# Zero-One Knapsack Value DP with Item Backtracking (`knapsack01_dp_rs_d68`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Solves the zero-one knapsack problem by filling a value table over item prefixes and capacities, then walks the table backwards to report the exact set of chosen item indices together with the maximum attainable value and its total weight.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(items * capacity) capacity sweep with a linear reconstruction pass` |
| **Space Complexity** | `O(items * capacity) value table` |

## Mathematical & Safety Invariants

- The chosen item indices form a strictly increasing subset of the input positions.
- The total weight of the chosen items never exceeds the capacity.
- The reported value equals the sum of the values of the chosen items and is maximal.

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
