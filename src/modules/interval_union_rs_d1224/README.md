# Sweepline Closed Interval Merge & Covered Length Calculator (`interval_union_rs_d1224`)

> Category: **Interval Algorithms** | Language: **Rust 2021**

## Overview

Merges overlapping closed intervals into minimal sorted disjoint spans and sums total covered length.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N log N) sort and linear union sweep` |
| **Space Complexity** | `O(N)` |

## Mathematical & Safety Invariants

- Resulting intervals are strictly disjoint and ordered ascending.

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
