# Maximum Cardinality Search Chordality Recognizer (`mcs_chordal_recognition_rs_d65`)

> Category: **Graph Algorithms** | Language: **Rust 2021**

## Overview

Runs maximum cardinality search to number every vertex by its count of already numbered neighbours, reverses the numbering into a candidate perfect elimination order, and verifies that later neighbours of each vertex form a clique to decide chordality.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V^2 + E) weighted selection passes plus O(V^2) perfect-elimination verification` |
| **Space Complexity** | `O(V^2) adjacency matrix plus weight, order, and position arrays` |

## Mathematical & Safety Invariants

- A graph is reported chordal exactly when the candidate order has no missing later-neighbour edge.
- Every reported elimination order is a permutation of all vertices.
- For a chordal graph the largest later-neighbour set plus one equals the maximum clique size.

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
