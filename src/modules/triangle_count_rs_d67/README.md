# Degree-Oriented Triangle Counting Engine (`triangle_count_rs_d67`)

> Category: **Graph Algorithms** | Language: **Rust 2021**

## Overview

Counts every triangle of an undirected simple graph by orienting each edge from the lower-degree endpoint to the higher-degree endpoint, intersecting forward adjacency sets so each triangle is discovered exactly once, and reporting both the total and the per-vertex incidence counts.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(sum over oriented edges of out-degree products) after degree ordering` |
| **Space Complexity** | `O(V + E) deduplicated adjacency plus O(V) incidence counters` |

## Mathematical & Safety Invariants

- Every triangle of the graph is counted exactly once by the degree orientation.
- The total triangle count equals one third of the sum of per-vertex incidence counts.
- Duplicate edges and self loops never change the triangle count.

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
