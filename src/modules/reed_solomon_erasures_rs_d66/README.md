# Reed-Solomon Erasure Codec over GF(256) (`reed_solomon_erasures_rs_d66`)

> Category: **Coding Theory** | Language: **Rust 2021**

## Overview

Encodes a systematic Reed-Solomon code by interpolating the message symbols at the first k evaluation points of GF(256) and evaluating the unique polynomial at all n points, then reconstructs every symbol from any k surviving positions by Lagrange interpolation and rejects survivors inconsistent with the interpolated polynomial.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n * k^2) Lagrange interpolation over GF(256) for encoding and erasure decoding` |
| **Space Complexity** | `O(n + k) symbol buffers and O(k) interpolation accumulators` |

## Mathematical & Safety Invariants

- The first k encoded symbols equal the original message symbols.
- Decoding succeeds whenever at least k of n symbols survive erasure.
- A received word that disagrees with the interpolated polynomial at a surviving position is rejected.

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
