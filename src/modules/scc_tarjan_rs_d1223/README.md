# Tarjan Single-Pass Strongly Connected Components in Safe Rust (`scc_tarjan_rs_d1223`)

> Category: **Graph Algorithms** | Language: **Rust 2021**

## Overview

Computes SCC component labels across directed graphs returning component count and per-node assignment vector.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V + E) low-link DFS stack extraction` |
| **Space Complexity** | `O(V + E)` |

## Mathematical & Safety Invariants

- Every cycle lies inside one single SCC component ID.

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
