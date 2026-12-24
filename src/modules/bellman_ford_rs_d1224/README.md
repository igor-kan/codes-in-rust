# Bellman-Ford Signed Shortest Paths with Cycle Detection (`bellman_ford_rs_d1224`)

> Category: **Shortest Paths** | Language: **Rust 2021**

## Overview

Computes signed shortest path distances from a source vertex returning None when a reachable negative cycle exists.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V * E) edge relaxation passes` |
| **Space Complexity** | `O(V)` |

## Mathematical & Safety Invariants

- Detects negative cycles cleanly and handles negative non-cyclic edges.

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
