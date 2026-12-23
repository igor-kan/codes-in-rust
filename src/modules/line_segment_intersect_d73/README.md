# Exact Integer Line Segment Intersection with Orientation Predicates (`line_segment_intersect_d73`)

> Category: **Computational Geometry** | Language: **Rust 2021**

## Overview

Determines whether two closed line segments in the integer plane intersect by evaluating four orientations with 128-bit cross products, detecting strict crossing cases as well as endpoint touches and collinear overlaps via bounding-box containment.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(1) arithmetic using 128-bit cross-product orientation tests` |
| **Space Complexity** | `O(1) point and orientation report storage` |

## Mathematical & Safety Invariants

- Intersection is symmetric under swapping the two segments and reversing either endpoint order.
- Any reported intersection implies overlapping axis-aligned bounding boxes.
- Collinear segments intersect if and only if at least one endpoint lies inside the other segment bounding range.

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
