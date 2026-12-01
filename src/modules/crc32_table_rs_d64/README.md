# Reflected CRC-32 Table Engine (`crc32_table_rs_d64`)

> Category: **Error Detection** | Language: **Rust 2021**

## Overview

Computes the reflected IEEE 802.3 CRC-32 checksum with a runtime-generated 256-entry table, supports incremental continuation from a prior digest, and reports the processed length alongside the final XOR-ed value.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n) byte loop with an O(256) precomputed reflected lookup table` |
| **Space Complexity** | `O(256) table plus constant state` |

## Mathematical & Safety Invariants

- The empty message has CRC-32 zero.
- Splitting a message and continuing from the first digest equals the one-shot checksum.
- Known check vectors match their published CRC-32 values.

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
