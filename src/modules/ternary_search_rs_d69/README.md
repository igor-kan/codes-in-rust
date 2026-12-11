# Integer Ternary Search Unimodal Peak Locator (`ternary_search_rs_d69`)

> Category: **Search Algorithms** | Language: **Rust 2021**

## Overview

Locates the maximum of a strictly unimodal integer sequence by probing two interior thirds, discarding the third that cannot hold the peak, and scanning the final two-element window exactly.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(log n) two-probe interval narrowing plus O(1) cleanup` |
| **Space Complexity** | `O(1) auxiliary indices` |

## Mathematical & Safety Invariants

- The returned index always addresses an element of the input.
- For a strictly bitonic input the returned index is the unique peak.
- The returned value is never smaller than any element of the input.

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
