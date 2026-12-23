# Binary-Lifting Tree LCA & Weighted Path Distance Query Engine (`lca_binary_rs_d1223`)

> Category: **Tree Algorithms** | Language: **Rust 2021**

## Overview

Answers arbitrary tree lowest common ancestor and weighted edge path lengths using binary ancestor jump tables.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N log N) ancestor table build and O(log N) LCA query` |
| **Space Complexity** | `O(N log N)` |

## Mathematical & Safety Invariants

- dist(u, v) == depth_dist[u] + depth_dist[v] - 2 * depth_dist[lca(u, v)].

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
