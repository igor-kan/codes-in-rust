# Jaro-Winkler Byte String Similarity Scorer (`jaro_winkler_rs_d68`)

> Category: **String Similarity** | Language: **Rust 2021**

## Overview

Scores the similarity of two byte strings by counting matching characters inside the Jaro window, halving the out-of-order mismatches into a transposition term, and boosting the base Jaro score with the length of the common prefix up to four characters.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n * m) match window scan plus O(n + m) transposition pass` |
| **Space Complexity** | `O(n + m) match flags` |

## Mathematical & Safety Invariants

- Identical strings score exactly one on both the Jaro and Winkler scales.
- Both scores always lie in the closed unit interval.
- The Winkler score is never smaller than the underlying Jaro score.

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
