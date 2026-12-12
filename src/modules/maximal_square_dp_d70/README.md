# Maximal All-Ones Square Dynamic Program (`maximal_square_dp_d70`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Finds the side length of the largest axis-aligned square of ones inside a binary grid by combining the top, left, and top-left neighbouring square sizes into a rolling one-dimensional table.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(rows * cols) rolling-row recurrence over the binary grid` |
| **Space Complexity** | `O(cols) rolling state rows` |

## Mathematical & Safety Invariants

- The reported area always equals the reported side squared.
- The reported side never exceeds the smaller grid dimension.
- A grid with no ones reports a zero side and zero area.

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
