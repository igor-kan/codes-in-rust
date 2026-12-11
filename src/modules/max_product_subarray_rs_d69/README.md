# Two-State Maximum Product Subarray Engine (`max_product_subarray_rs_d69`)

> Category: **Arrays** | Language: **Rust 2021**

## Overview

Finds the largest product of any non-empty contiguous subarray by carrying both the running maximum and the running minimum, because a deeply negative prefix flips into the optimum when multiplied by the next negative value.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n) single pass tracking running maximum and minimum products` |
| **Space Complexity** | `O(1) auxiliary scalars` |

## Mathematical & Safety Invariants

- The reported value is at least the largest single element of the input.
- An empty input reports zero without entering the scan.
- Reversing the input never changes the reported maximum product.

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
