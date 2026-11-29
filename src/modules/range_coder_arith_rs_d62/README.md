# Adaptive Arithmetic Range Coder with Bit Underflow (`range_coder_arith_rs_d62`)

> Category: **Entropy Coding** | Language: **Rust 2021**

## Overview

Encodes byte streams with an adaptive order-zero arithmetic coder that tracks cumulative frequencies, emits underflow bits through the classic E1/E2/E3 scaling loop, and terminates with an explicit end symbol.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n * A) encode and decode for alphabet size A, O(n) output bits` |
| **Space Complexity** | `O(A) frequency model plus O(n) bit buffer` |

## Mathematical & Safety Invariants

- Decoding an encoded stream reproduces the original bytes exactly.
- The frequency model is updated identically on the encoder and decoder paths.
- The end-of-stream symbol is never part of the decoded payload.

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
