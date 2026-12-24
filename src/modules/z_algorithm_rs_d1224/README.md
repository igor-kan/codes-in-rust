# Gusfield Z-Array Linear Pattern Occurrence Finder (`z_algorithm_rs_d1224`)

> Category: **String Algorithms** | Language: **Rust 2021**

## Overview

Computes Z[i] = LCP(S, S[i..]) in strict linear time over byte slices locating all pattern occurrences.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N + M) Z-box prefix match scan` |
| **Space Complexity** | `O(N + M)` |

## Mathematical & Safety Invariants

- Every matched index matches exact needle byte slice equality.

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
