# ID3 Entropy Decision Tree Induction with Tie-Broken Splits (`id3_decision_tree_d73`)

> Category: **Machine Learning** | Language: **Rust 2021**

## Overview

Trains a deterministic ID3 decision tree over discrete byte-valued features by repeatedly selecting the feature with maximum information gain, breaking ties by the lowest feature index, and stopping on purity, depth limits, or missing splits.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(F * N * V) recursive split selection with entropy gain evaluation` |
| **Space Complexity** | `O(N * F) recursive sample partitions and tree nodes` |

## Mathematical & Safety Invariants

- A pure sample set always produces a leaf carrying the shared label.
- Every split reduces the weighted class entropy unless no informative feature remains.
- Prediction on an unseen feature value falls back to the node default majority label.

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
