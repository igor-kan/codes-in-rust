# Uniform Range Bucket Sort with Insertion-Sorted Buckets (`bucket_sort_uniform_d73`)

> Category: **Sorting** | Language: **Rust 2021**

## Overview

Sorts integer values by distributing them across a fixed number of equal-width range buckets derived from the true minimum and maximum, sorting each bucket with insertion sort, and concatenating buckets in ascending range order.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n + k * (n/k)^2) average with linear range distribution and insertion sort` |
| **Space Complexity** | `O(n + k) bucket vectors and sorted output buffer` |

## Mathematical & Safety Invariants

- The returned slice is a permutation of the input sorted in nondecreasing order.
- The original input slice is never mutated.
- Every non-empty input uses at least one bucket and preserves the requested bucket count when positive.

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
