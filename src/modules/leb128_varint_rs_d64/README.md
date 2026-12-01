# LEB128 ZigZag Variable-Length Integer Codec (`leb128_varint_rs_d64`)

> Category: **Serialization** | Language: **Rust 2021**

## Overview

Encodes unsigned 64-bit values as little-endian base-128 groups and signed values through ZigZag mapping, with a decoder that rejects truncation, overlong encodings, and values that cannot fit in 64 bits.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(b) linear encode and decode over 7-bit continuation groups` |
| **Space Complexity** | `O(b) encoded buffer with constant decoder state` |

## Mathematical & Safety Invariants

- Decoding an encoded unsigned value restores it with the exact consumed byte count.
- ZigZag encoding is a bijection between signed and unsigned 64-bit values.
- Truncated or overflowing encodings are rejected with an error.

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
