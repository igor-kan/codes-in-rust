# Euler Pentagonal Partition Counter (`euler_partition_rs_d66`)

> Category: **Combinatorics** | Language: **Rust 2021**

## Overview

Counts integer partitions with Euler's generalized pentagonal number recurrence and counts partitions into distinct parts with a descending 0/1 dynamic program that agrees with the classical odd-parts identity.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n^2) pentagonal recurrence for p(n) and O(n^2) subset dynamic program for distinct partitions` |
| **Space Complexity** | `O(n) rolling table of partition counts` |

## Mathematical & Safety Invariants

- The partition count of n equals the number of nonincreasing sequences of positive integers summing to n.
- The distinct-partition count of n equals the partition count of n into odd parts.
- The recurrence reproduces the base value p(0) = 1 and the initial sequence one through ten.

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
