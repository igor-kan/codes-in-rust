# Critical-Bit Binary Radix Tree with Prefix Enumeration (`critbit_tree_rs_d62`)

> Category: **String Indexes** | Language: **Rust 2021**

## Overview

Maintains a crit-bit tree over byte-string keys in an arena of nodes, branching only on the first discriminating bit of each key pair and enumerating every stored key that starts with a queried prefix.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(k) insert and lookup over k key bits, O(m + k) prefix enumeration` |
| **Space Complexity** | `O(total key bytes)` |

## Mathematical & Safety Invariants

- Every internal node stores the one bit position where its two subtrees diverge.
- All keys reported for a prefix share that prefix and are returned in ascending order.
- Inserting an existing key updates its value without changing the tree size.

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
