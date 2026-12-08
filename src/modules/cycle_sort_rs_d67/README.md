# In-Place Cycle Sort Permutation Sorter (`cycle_sort_rs_d67`)

> Category: **Sorting** | Language: **Rust 2021**

## Overview

Sorts a slice of integers in place by walking each cycle of the permutation that sends every element to its final rank, rotating the cycle members into position so the algorithm performs the theoretically minimal number of writes while tolerating duplicates.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n^2) worst-case rank scan with the minimal number of element writes` |
| **Space Complexity** | `O(1) auxiliary storage` |

## Mathematical & Safety Invariants

- The output slice is sorted in non-decreasing order.
- The output is a permutation of the input multiset.
- Already ordered input produces zero writes.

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
