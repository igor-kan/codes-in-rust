# DSATUR Saturation-Degree Graph Coloring Heuristic (`dsatur_graph_color_d71`)

> Category: **Graph Coloring** | Language: **Rust 2021**

## Overview

Orders vertices dynamically by DSATUR: at each step it colors the uncolored vertex with the largest number of distinct colored neighbors, breaking ties by larger degree, and assigns it the smallest color absent from its neighbors.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V^2 + V*E) saturation scans and smallest-available color selection` |
| **Space Complexity** | `O(V + E) adjacency, color, and timestamp arrays` |

## Mathematical & Safety Invariants

- No edge connects two vertices that received the same color.
- An edgeless non-empty graph receives exactly one color.
- The number of colors never exceeds the vertex count.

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
