# Longest Repeat-Free Substring Sliding Window (`longest_unique_substring_d70`)

> Category: **String Algorithms** | Language: **Rust 2021**

## Overview

Finds the length of the longest contiguous substring that contains no repeated byte by advancing one window and moving its left edge past the previous occurrence of the repeated byte.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n) single pass with a last-seen index table` |
| **Space Complexity** | `O(1) fixed 256-entry last-seen table` |

## Mathematical & Safety Invariants

- The reported length never exceeds the input length.
- A non-empty input always reports a length of at least one.
- The reported optimal window contains only distinct bytes.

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
