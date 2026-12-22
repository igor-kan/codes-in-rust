# Convex Polygon Minimum-Weight Triangulation Interval DP (`polygon_triangulation_dp_d72`)

> Category: **Dynamic Programming** | Language: **Rust 2021**

## Overview

Finds the minimum total triangle weight sum w[i]*w[k]*w[j] over all triangulations of a convex polygon with vertex weights, using the interval recurrence dp[i][j] = min over k of dp[i][k] + dp[k][j] + w[i]*w[k]*w[j].

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(n^3) interval DP over split vertices` |
| **Space Complexity** | `O(n^2) triangular cost table` |

## Mathematical & Safety Invariants

- Polygons with fewer than three vertices require zero triangles and zero cost.
- An n-vertex polygon (n >= 3) always uses exactly n - 2 triangles.
- Scaling every vertex weight by a positive constant c scales the optimal cost by c cubed.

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
