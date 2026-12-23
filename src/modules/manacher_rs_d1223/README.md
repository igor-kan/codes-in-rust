# Linear-Time Manacher Longest Palindromic Substring Span (`manacher_rs_d1223`)

> Category: **String Algorithms** | Language: **Rust 2021**

## Overview

Returns (start, length) of the longest contiguous palindrome inside a byte slice in strict linear time.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N) odd and even center-mirror expansion` |
| **Space Complexity** | `O(N)` |

## Mathematical & Safety Invariants

- Extracted substring equals its own reversal.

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
