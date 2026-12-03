# FIFO Push-Relabel Preflow Maximizer (`push_relabel_flow_rs_d65`)

> Category: **Network Flow** | Language: **Rust 2021**

## Overview

Computes maximum s-t flow with a preflow initialized by saturating source arcs, then repeatedly discharges FIFO-active vertices through admissible height-one edges and relabels trapped vertices to the minimum residual neighbour height plus one.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V^3) generic push-relabel with FIFO active-vertex discharge and relabeling` |
| **Space Complexity** | `O(V + E) residual adjacency, height, excess, and queue buffers` |

## Mathematical & Safety Invariants

- The returned flow value equals the capacity of a minimum s-t cut.
- Residual capacities stay nonnegative throughout every push operation.
- A source equal to the sink yields zero flow without touching the network.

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
