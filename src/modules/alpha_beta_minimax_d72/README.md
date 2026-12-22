# Alpha-Beta Pruning Minimax Evaluator on a Binary Game Tree (`alpha_beta_minimax_d72`)

> Category: **Game Tree Search** | Language: **Rust 2021**

## Overview

Evaluates a perfect binary minimax game tree stored as heap-indexed leaf scores, alternating maximizing and minimizing levels while propagating alpha and beta bounds to prune provably irrelevant subtrees and reporting the value along with visited-node and prune counts.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(2^d) worst-case nodes with alpha-beta cutoffs on a depth-d tree` |
| **Space Complexity** | `O(d) recursion stack over a flat leaf-score array` |

## Mathematical & Safety Invariants

- The pruned value always equals the unpruned minimax value of the same tree.
- Visited node count never exceeds the total node count 2^(d+1) - 1.
- Negating all leaf scores and swapping to minimize at the root negates the returned value.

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
