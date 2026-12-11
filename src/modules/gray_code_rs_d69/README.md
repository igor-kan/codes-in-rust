# Reflected Binary Gray Codec and Sequencer (`gray_code_rs_d69`)

> Category: **Bit Manipulation** | Language: **Rust 2021**

## Overview

Implements the reflected binary Gray code through the single-shift exclusive-or encoding, the folded exclusive-or decoding, and a sequence builder whose neighbours differ in exactly one bit.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(1) encode and O(log value) decode with O(2^bits) sequence build` |
| **Space Complexity** | `O(2^bits) sequence vector` |

## Mathematical & Safety Invariants

- Encoding and then decoding any 64-bit value recovers it exactly.
- Consecutive codewords in a built sequence differ in exactly one bit.
- A sequence of k bits contains exactly two to the k distinct codewords.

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
