# Inclusive Interval Merge Sweep Engine (`interval_merge_rs_d68`)

> Category: **Interval Algorithms** | Language: **Rust 2021**

## Overview

Merges a collection of closed integer intervals by sorting on the start coordinate and then sweeping once, extending the current interval whenever the next start does not exceed the current end and emitting a sorted, disjoint cover.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n log n) start-ordered sort plus O(n) linear merge sweep` |
| **Space Complexity** | `O(n) sorted copy and output buffer` |

## Mathematical & Safety Invariants

- Output intervals are ordered by start coordinate and pairwise disjoint.
- The union of the output intervals equals the union of all valid input intervals.
- Re-running the merge on its own output returns the same intervals unchanged.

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
