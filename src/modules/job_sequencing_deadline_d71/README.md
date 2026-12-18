# Greedy Maximum-Profit Job Sequencing with Deadlines (`job_sequencing_deadline_d71`)

> Category: **Greedy Scheduling** | Language: **Rust 2021**

## Overview

Selects a maximum-profit subset of unit-time jobs with deadlines by processing profits in descending order and using a disjoint-set parent table to place each accepted job into the latest free slot at or before its deadline.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n log n + d + n alpha(d)) profit sort and union-find slot search` |
| **Space Complexity** | `O(n + d) ordering, parent, and slot arrays` |

## Mathematical & Safety Invariants

- Every scheduled job occupies a slot between 1 and its own deadline.
- No two scheduled jobs occupy the same slot.
- Reported total profit equals the sum of profits of the jobs referenced by the slots.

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
