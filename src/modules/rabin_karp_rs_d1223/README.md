# Rolling Polynomial Hash Substring Counter in Safe Rust (`rabin_karp_rs_d1223`)

> Category: **String Matching** | Language: **Rust 2021**

## Overview

Scans byte slices via base-131 rolling hashes mod 1_000_000_007 verifying exact byte equality on hash matches.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(N + M) modular rolling window hash` |
| **Space Complexity** | `O(1)` |

## Mathematical & Safety Invariants

- Zero false positives via exact slice confirmation on every hash hit.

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
