# Tree Maximum-Weight Independent Set Dynamic Program (`tree_mwis_dp_d71`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Computes a maximum-total-weight independent vertex set of a weighted tree by rooting it and evaluating include and exclude DP states in reverse traversal order, then reconstructing the chosen vertices.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n) iterative traversal with constant-work include/exclude merges` |
| **Space Complexity** | `O(n) adjacency, parent, order, and DP arrays` |

## Mathematical & Safety Invariants

- Selected vertices never share an edge.
- The reported weight equals the sum of weights of the selected vertices.
- A tree with all negative vertex weights reports an empty selection with zero weight.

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
