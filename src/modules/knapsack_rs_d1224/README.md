# Space-Compressed 0/1 Knapsack Dynamic Programming Solver (`knapsack_rs_d1224`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Solves 0/1 knapsack maximization in O(W) memory iterating capacities descending.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N * W) reverse-capacity transition` |
| **Space Complexity** | `O(W)` |

## Mathematical & Safety Invariants

- Matches exact optimal value under strict weight capacity bound.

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
