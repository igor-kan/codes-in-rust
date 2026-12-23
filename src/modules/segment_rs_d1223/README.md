# Iterative Non-Commutative Monoid Segment Tree (`segment_rs_d1223`)

> Category: **Segment Trees** | Language: **Rust 2021**

## Overview

Combines left and right accumulators separately to support arbitrary associative non-commutative monoids without recursion.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log N) iterative point update and half-open [l, r) fold` |
| **Space Complexity** | `O(2 * N)` |

## Mathematical & Safety Invariants

- Query fold preserves exact left-to-right element merge order.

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
