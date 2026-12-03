# Merge-Sort Tree Range Threshold and Selection (`merge_sort_tree_rs_d65`)

> Category: **Range Query Structures** | Language: **Rust 2021**

## Overview

Stores every segment-tree node as the sorted multiset of its interval, answering count-at-most-threshold queries by binary searching the O(log N) canonical nodes and k-th smallest queries by binary searching a value against those counts.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log^2 N) count-less-or-equal and binary-searched k-th smallest queries` |
| **Space Complexity** | `O(N log N) merged sorted node buffers` |

## Mathematical & Safety Invariants

- The threshold count equals the number of values at most the threshold in the queried inclusive range.
- The k-th smallest result is the k-th element of the sorted queried slice.
- Out-of-range thresholds or selection ranks return None or zero without panicking.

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
