# Boolean Expression Parenthesization Count Interval DP (`boolean_parenthesization_dp_d72`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Counts the number of full parenthesizations of a boolean expression with AND, OR, and XOR operators that evaluate to true and to false, using interval DP tables merged over every split operator.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n^3) interval DP over operand ranges and split operators` |
| **Space Complexity** | `O(n^2) true and false count tables` |

## Mathematical & Safety Invariants

- True and false counts always sum to the Catalan number of the operand count minus one.
- An expression whose operators are all AND and values all true is true in every parenthesization.
- Invalid operator symbols or mismatched operator counts yield zero counts.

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
