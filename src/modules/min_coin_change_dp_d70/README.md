# Unbounded Minimum Coin Change Solver (`min_coin_change_dp_d70`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Computes the fewest coins whose positive denominations sum exactly to a target amount using an unbounded bottom-up recurrence, and reports infeasibility when no combination reaches the target.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(amount * coinCount) bottom-up unbounded knapsack recurrence` |
| **Space Complexity** | `O(amount) minimum-coin accumulator` |

## Mathematical & Safety Invariants

- A feasible answer never uses more coins than the target amount.
- A zero target is always feasible with zero coins.
- A reported zero coin count only occurs for a feasible zero target.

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
