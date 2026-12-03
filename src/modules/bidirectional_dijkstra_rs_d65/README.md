# Bidirectional Nonnegative Shortest-Path Engine (`bidirectional_dijkstra_rs_d65`)

> Category: **Graph Algorithms** | Language: **Rust 2021**

## Overview

Finds the shortest nonnegative-weight path between a source and target by expanding forward and backward Dijkstra frontiers in key order, maintaining the best meeting distance and stopping when the frontier keys can no longer improve it.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O((V + E) log V) alternating forward and reverse Dijkstra expansions` |
| **Space Complexity** | `O(V + E) two distance arrays, two heaps, and forward and reverse adjacency` |

## Mathematical & Safety Invariants

- When a path exists the reported distance equals the Bellman-Ford shortest distance.
- An unreachable target yields no distance instead of a sentinel integer.
- A source equal to the target reports distance zero after settling one node.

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
