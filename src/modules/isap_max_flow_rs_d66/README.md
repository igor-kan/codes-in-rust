# ISAP Gap-Relabel Maximum Flow Solver (`isap_max_flow_rs_d66`)

> Category: **Network Flow** | Language: **Rust 2021**

## Overview

Computes maximum s-t flow with the improved shortest augmenting path method, maintaining exact distance-to-sink labels, a gap heuristic that stops relabelling once an empty label class appears, and current-arc pointers that avoid rescanning saturated edges.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V^2 * E) improved shortest augmenting path with distance labels, gap heuristic, and current-arc pointers` |
| **Space Complexity** | `O(V + E) residual adjacency, distance labels, gap counters, and parent arcs` |

## Mathematical & Safety Invariants

- The returned flow equals the capacity of a minimum s-t cut.
- Every augmentation uses only residual edges with positive capacity.
- Flow is zero whenever the sink is unreachable from the source in the residual graph.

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
