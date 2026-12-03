# Centroid Decomposition Distance-Pair Cutter (`centroid_decomposition_rs_d65`)

> Category: **Tree Algorithms** | Language: **Rust 2021**

## Overview

Builds a centroid decomposition of an unrooted tree and counts unordered vertex pairs whose tree distance is at most a supplied limit by aggregating sorted centroid distance lists and subtracting each child branch contribution.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N log N) decomposition with sorted distance counting per centroid layer` |
| **Space Complexity** | `O(N) adjacency, centroid-tree, size, and distance buffers` |

## Mathematical & Safety Invariants

- The reported pair count equals the number of unordered distinct vertex pairs within the distance limit.
- Every centroid-tree parent link points to a centroid of an enclosing component.
- Centroid depths are nondecreasing from the root of the centroid tree to its leaves.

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
