# Deterministic Min-Heap Kahn DAG Topological Sorter (`toposort_rs_d1223`)

> Category: **Graph Algorithms** | Language: **Rust 2021**

## Overview

Produces the lexicographically smallest topological ordering of a directed acyclic graph and returns None when cycles exist.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O((V + E) log V) lexicographic zero-indegree release` |
| **Space Complexity** | `O(V + E)` |

## Mathematical & Safety Invariants

- Rejects cyclic graphs cleanly and orders every edge u -> v forward.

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
