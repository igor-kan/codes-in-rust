# Reduced Ordered Binary Decision Diagram with Apply Cache (`robdd_reduce_rs_d62`)

> Category: **Boolean Decision Diagrams** | Language: **Rust 2021**

## Overview

Builds reduced ordered binary decision diagrams for Boolean functions over a fixed variable order, combining diagrams with memoized apply operations, structural reduction, and exact model counting.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(|A| * |B|) apply over node sets, O(nodes) satisfying-count recursion` |
| **Space Complexity** | `O(nodes) unique and memo tables` |

## Mathematical & Safety Invariants

- Shannon expansion nodes are unique for each variable, low, and high triple.
- Nodes with identical low and high children are eliminated during construction.
- The satisfying count matches brute-force enumeration of all assignments.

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
