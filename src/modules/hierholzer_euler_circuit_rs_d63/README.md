# Hierholzer Directed Eulerian Circuit Extractor (`hierholzer_euler_circuit_rs_d63`)

> Category: **Graph Traversal** | Language: **Rust 2021**

## Overview

Extracts an Eulerian circuit from a balanced directed graph by repeatedly consuming unused outgoing edges along a depth-first walk and splicing completed cycles through an explicit stack.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V + E) edge-consume traversal with an explicit vertex stack` |
| **Space Complexity** | `O(V + E) adjacency, cursor, and used-edge arrays` |

## Mathematical & Safety Invariants

- Every input edge is consumed exactly once by the returned circuit.
- Consecutive circuit vertices form directed edges of the input graph.
- Unbalanced or disconnected non-isolated graphs are rejected.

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
