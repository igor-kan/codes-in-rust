# Koenig Bipartite Minimum Vertex Cover via Alternating Reachability (`konig_min_vertex_cover_d72`)

> Category: **Graph Matching** | Language: **Rust 2021**

## Overview

Computes a minimum vertex cover of a bipartite graph by first building a maximum matching with augmenting paths and then returning (Left \ Z_Left) union (Right intersect Z_Right) where Z is the set of vertices reachable by alternating unmatched-left and matched-right edges.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V * E) augmenting-path matching plus O(V + E) alternating reachability` |
| **Space Complexity** | `O(V + E) adjacency lists, matching arrays, and reachability flags` |

## Mathematical & Safety Invariants

- Every valid edge has at least one endpoint in the returned cover.
- The returned cover size equals the maximum matching cardinality.
- The cover contains no vertices outside the supplied bipartition.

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
