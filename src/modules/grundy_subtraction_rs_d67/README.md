# Sprague-Grundy Subtraction Game Solver (`grundy_subtraction_rs_d67`)

> Category: **Game Theory** | Language: **Rust 2021**

## Overview

Computes Grundy numbers for the impartial subtraction game in which a player removes any allowed positive amount not exceeding the pile, taking the mex of every reachable successor value, and reports both the full table and the winning flag for each position.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n * m) mex dynamic program over pile sizes and legal moves` |
| **Space Complexity** | `O(n) Grundy values and win flags` |

## Mathematical & Safety Invariants

- The Grundy value of a position is the mex of the Grundy values of all positions reachable by one legal move.
- A non-zero Grundy value marks a winning position for the player to move.
- Removing from an empty pile is never legal and leaves the Grundy value zero.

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
