# Byte-Slice Knuth-Morris-Pratt Overlapping Pattern Locator (`kmp_rs_d1223`)

> Category: **String Matching** | Language: **Rust 2021**

## Overview

Computes the KMP prefix function over raw UTF-8 byte slices returning all overlapping occurrence offsets.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N + M) zero-backtracking scan` |
| **Space Complexity** | `O(M)` |

## Mathematical & Safety Invariants

- Matches exact overlapping byte offsets matching naive slice windows.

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
