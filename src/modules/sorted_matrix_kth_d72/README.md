# Kth Smallest Element in a Row-Column Sorted Matrix (`sorted_matrix_kth_d72`)

> Category: **Searching** | Language: **Rust 2021**

## Overview

Finds the kth smallest element of a matrix whose rows and columns are each sorted using binary search on the value range and an O(rows + cols) top-right staircase scan to count entries less than or equal to a candidate value.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O((rows + cols) * log(value range)) staircase counting binary search` |
| **Space Complexity** | `O(1) auxiliary space beyond the input matrix` |

## Mathematical & Safety Invariants

- The returned value appears in the matrix and has exactly k - 1 or fewer strictly smaller entries.
- Out-of-range k, empty matrices, ragged rows, or unsorted inputs return None.
- The query is deterministic and each staircase count probe touches at most rows + cols - 1 cells.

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
