# Sutherland-Hodgman Convex Rectangle Polygon Clipper (`sutherland_hodgman_rs_d67`)

> Category: **Computational Geometry** | Language: **Rust 2021**

## Overview

Clips an arbitrary polygon against an axis-aligned rectangle through four successive Sutherland-Hodgman half-plane passes, preserving vertex order, inserting boundary intersections on every crossing, and dropping the polygon whenever a pass leaves no vertices.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(V) four half-plane passes over the polygon vertices` |
| **Space Complexity** | `O(V) intermediate ordered vertex buffers` |

## Mathematical & Safety Invariants

- Every returned vertex lies inside the closed axis-aligned clipping rectangle.
- Clipping a polygon that already fits inside the rectangle preserves its vertices and order.
- The clipped polygon area is never larger than the original polygon area.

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
