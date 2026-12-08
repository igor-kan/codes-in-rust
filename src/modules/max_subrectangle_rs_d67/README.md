# Maximum Sum Subrectangle 2D Kadane Engine (`max_subrectangle_rs_d67`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Finds the maximum total over every axis-aligned subrectangle of an integer matrix by compressing each pair of row boundaries into a one-dimensional column sum and running Kadane's linear scan to recover the best row band and column interval.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(rows^2 * cols) row-band compression with a linear Kadane column scan` |
| **Space Complexity** | `O(cols) compressed column accumulation buffer` |

## Mathematical & Safety Invariants

- The reported sum equals the total of the returned rectangle.
- The returned rectangle is non-empty and lies inside the matrix bounds.
- No alternative axis-aligned subrectangle has a strictly larger total.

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
