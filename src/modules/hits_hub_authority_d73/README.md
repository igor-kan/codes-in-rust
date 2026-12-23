# HITS Hub and Authority Link Analysis with L2 Normalization (`hits_hub_authority_d73`)

> Category: **Graph Ranking** | Language: **Rust 2021**

## Overview

Computes Kleinberg HITS hub and authority scores on a directed graph by repeatedly updating authority scores as the sum of incoming hub scores, normalizing them to unit Euclidean length, updating hub scores as the sum of outgoing authority scores, and normalizing again.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(iterations * (V + E)) alternating authority and hub matrix updates` |
| **Space Complexity** | `O(V) hub, authority, and scratch score vectors` |

## Mathematical & Safety Invariants

- Both score vectors have Euclidean norm zero for an edgeless graph or unit norm otherwise.
- Every reported score is finite and non-negative.
- A node with no outgoing edges receives zero hub score and a node with no incoming edges receives zero authority score.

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
