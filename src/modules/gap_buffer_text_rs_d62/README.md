# Cursor Gap Buffer with Amortized Constant-Time Editing (`gap_buffer_text_rs_d62`)

> Category: **Text Buffers** | Language: **Rust 2021**

## Overview

Maintains editable byte text as two contiguous runs separated by a movable gap, so typing and backspacing near the cursor touch one cell while arbitrary cursor jumps rotate bytes through the gap.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(1) amortized insertion and backspace, O(k) cursor movement by k bytes` |
| **Space Complexity** | `O(text length) plus gap capacity` |

## Mathematical & Safety Invariants

- The cursor equals the start offset of the gap at every observable point.
- Cursor movement never changes the logical text, only the gap location.
- Deleting more characters than precede the cursor removes exactly the preceding text.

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
