# Idempotent Sparse Table for O(1) Range Minimum Queries (`sparse_table_rs_d1224`)

> Category: **Range Queries** | Language: **Rust 2021**

## Overview

Precomputes power-of-two interval minima so overlapping queries answer in constant time.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N log N) build and O(1) closed-range RMQ` |
| **Space Complexity** | `O(N log N)` |

## Mathematical & Safety Invariants

- Matches exact slice minimum across every queried closed range.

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
