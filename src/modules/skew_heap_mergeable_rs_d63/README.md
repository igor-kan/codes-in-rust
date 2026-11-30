# Self-Adjusting Skew Heap with Constant-Worst-Case Merge (`skew_heap_mergeable_rs_d63`)

> Category: **Priority Queues** | Language: **Rust 2021**

## Overview

Implements a mergeable min-heap by recursively merging the larger root with the smaller root's right spine and eagerly swapping children, yielding amortized logarithmic operations without balance metadata.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log n) amortized push, pop, and merge via recursive child swapping` |
| **Space Complexity** | `O(n) nodes with two optional child links each` |

## Mathematical & Safety Invariants

- Popping repeatedly emits values in non-decreasing order.
- Merging preserves the multiset union of both heaps.
- The stored size always equals the number of reachable nodes.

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
