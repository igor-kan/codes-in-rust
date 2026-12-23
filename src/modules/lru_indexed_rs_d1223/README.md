# Arena-Indexed Safe-Rust O(1) LRU Eviction Cache (`lru_indexed_rs_d1223`)

> Category: **Caching & Eviction** | Language: **Rust 2021**

## Overview

Uses integer index links inside a Vec arena coupled with a HashMap for strictly safe O(1) least-recently-used eviction.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(1) get/put with zero unsafe pointers` |
| **Space Complexity** | `O(C) arena slots + HashMap` |

## Mathematical & Safety Invariants

- Evicts strictly least recently touched entry whenever capacity is exceeded.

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
