# AHU Canonical-Tree Isomorphism Discriminator (`ahul_tree_isomorphism_rs_d65`)

> Category: **Tree Algorithms** | Language: **Rust 2021**

## Overview

Decides unrooted tree isomorphism with the Aho-Hopcroft-Ullman canonical form: peels leaves to locate one or two centers, roots the tree at each center, sorts child encodings recursively, and compares the minimal canonical strings.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N log N) recursive center-rooted canonical encodings with child-string sorting` |
| **Space Complexity** | `O(N) adjacency plus canonical string storage` |

## Mathematical & Safety Invariants

- Two trees are reported isomorphic exactly when their minimal center-rooted canonical strings are equal.
- Relabeling the vertices of a tree by any permutation leaves its canonical string unchanged.
- A single-vertex tree and an empty tree are each handled without special center failures.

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
