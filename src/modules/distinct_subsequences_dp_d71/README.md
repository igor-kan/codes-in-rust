# Distinct Subsequences Count with Last-Occurrence Table (`distinct_subsequences_dp_d71`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Counts all distinct subsequences (including the empty subsequence) of an ASCII string using the recurrence total(i) = 2*total(i-1) - total(previous_same - 1), saturating at 2^60 to stay overflow-safe.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n) single pass with last-occurrence subtraction` |
| **Space Complexity** | `O(n) prefix-count table and O(1) last-occurrence table` |

## Mathematical & Safety Invariants

- The empty string has exactly one distinct subsequence.
- Every non-empty string has at least two distinct subsequences (empty and itself).
- A string of n repetitions of one byte has exactly n + 1 distinct subsequences.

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
