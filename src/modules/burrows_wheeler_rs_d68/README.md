# Cyclic Burrows-Wheeler Transform Codec (`burrows_wheeler_rs_d68`)

> Category: **String Transforms** | Language: **Rust 2021**

## Overview

Transforms a byte slice with the cyclic Burrows-Wheeler rotation sort, recording the last column and the primary row, then inverts the transform through the stable first-column mapping and a backward walk from the primary row.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n log n) rotation ordering with O(n) symbol comparison` |
| **Space Complexity** | `O(n) rotation order and index buffers` |

## Mathematical & Safety Invariants

- Decoding the encoded last column at the recorded primary row recovers the input exactly.
- The encoded output has the same length as the input.
- The recorded primary row is a valid row index whenever the input is non-empty.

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
