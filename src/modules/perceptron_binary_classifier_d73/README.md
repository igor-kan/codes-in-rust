# Rosenblatt Perceptron Binary Linear Classifier with Margin Updates (`perceptron_binary_classifier_d73`)

> Category: **Machine Learning** | Language: **Rust 2021**

## Overview

Trains a binary perceptron classifier over floating-point feature vectors with signed labels using repeated passes that add scaled sample vectors to the weight vector and bias whenever a prediction is incorrect, stopping early on a full pass without updates.

## Complexity Guarantees

| Metric | Asymptotic Bound |
| :--- | :--- |
| **Time Complexity** | `O(epochs * samples * features) repeated linear update passes` |
| **Space Complexity** | `O(features) weight vector and scalar bias state` |

## Mathematical & Safety Invariants

- Prediction returns exactly plus one or minus one for every input vector.
- Every update moves the decision value of the misclassified sample toward its label.
- A linearly separable dataset reaches zero training errors when the update count converges.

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
