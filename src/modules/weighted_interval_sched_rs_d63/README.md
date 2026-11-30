# Weighted Interval Scheduling with Binary Predecessors (`weighted_interval_sched_rs_d63`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Selects a maximum-weight set of pairwise non-overlapping half-open intervals by sorting on finishing time, binary-searching the last compatible predecessor, and reconstructing the optimal take decisions.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n log n) sort and predecessor search followed by O(n) DP` |
| **Space Complexity** | `O(n) DP, predecessor, and take tables` |

## Mathematical & Safety Invariants

- Chosen intervals are pairwise non-overlapping and sorted by start time.
- The reported weight equals the subset weight and the brute-force optimum.
- Negative-weight intervals are never taken when skipping is available.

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
