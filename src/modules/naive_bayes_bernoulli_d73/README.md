# Bernoulli Naive Bayes Classifier with Laplace Log-Likelihood Scoring (`naive_bayes_bernoulli_d73`)

> Category: **Statistical Classification** | Language: **Rust 2021**

## Overview

Trains a Bernoulli naive Bayes model counting per-class document frequencies and per-feature presence counts, applies add-one Laplace smoothing to both present and absent feature probabilities, and predicts the class maximizing log-prior plus summed log-likelihoods.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(samples * features) training plus O(classes * features) prediction` |
| **Space Complexity** | `O(classes * features) count tables and model parameters` |

## Mathematical & Safety Invariants

- Every predicted label belongs to the sorted set of labels observed during training.
- Laplace smoothing keeps every per-feature probability strictly between zero and one.
- Prediction is deterministic and breaks exact score ties in favor of the smallest class label.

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
