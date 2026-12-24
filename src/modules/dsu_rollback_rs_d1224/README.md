# Rollback-Capable Union-by-Rank Disjoint Set Partition (`dsu_rollback_rs_d1224`)

> Category: **Disjoint Sets** | Language: **Rust 2021**

## Overview

Tracks DSU parent and rank edits on an explicit undo stack enabling exact checkpoint restoration.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log N) union/find + O(1) per-merge rewind` |
| **Space Complexity** | `O(N + U)` |

## Mathematical & Safety Invariants

- Rewinding to snapshot restores exact component count and disjointness.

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
