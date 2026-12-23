#![allow(dead_code)]
mod types;
mod errors;
mod interface;
mod core;
mod validation;
mod fast_path;
mod concurrent;
mod invariants;

#[test]
fn test_unit_perceptron_binary_classifier_d73() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{evaluate, predict, train_perceptron};
use crate::types::Perceptron;
let samples: Vec<(Vec<f64>, i32)> = vec![
    (vec![2.0, 2.0], 1),
    (vec![3.0, 1.0], 1),
    (vec![1.0, 3.0], 1),
    (vec![-2.0, -2.0], -1),
    (vec![-3.0, -1.0], -1),
    (vec![-1.0, -3.0], -1),
];
let model: Perceptron = train_perceptron(&samples, 60, 0.1);
assert_eq!(model.weights.len(), 2);
assert_eq!(evaluate(&model, &samples), samples.len());
assert!(model.updates > 0);
for (features, label) in &samples {
    let target = if *label >= 0 { 1 } else { -1 };
    assert_eq!(predict(features, &model.weights, model.bias), target);
}
let or_data: Vec<(Vec<f64>, i32)> = vec![
    (vec![0.0, 0.0], -1),
    (vec![0.0, 1.0], 1),
    (vec![1.0, 0.0], 1),
    (vec![1.0, 1.0], 1),
];
let or_model = train_perceptron(&or_data, 120, 0.1);
assert_eq!(evaluate(&or_model, &or_data), 4);
assert!(or_model.updates > 0);
let single: Vec<(Vec<f64>, i32)> = vec![(vec![2.0, -1.0], -1)];
let single_model = train_perceptron(&single, 20, 0.1);
assert_eq!(predict(&[2.0, -1.0], &single_model.weights, single_model.bias), -1);
assert!(single_model.updates >= 1);
let empty: Vec<(Vec<f64>, i32)> = Vec::new();
let empty_model = train_perceptron(&empty, 10, 0.1);
assert!(empty_model.weights.is_empty());
assert_eq!(empty_model.bias, 0.0);
assert_eq!(empty_model.updates, 0);
assert_eq!(evaluate(&empty_model, &empty), 0);
assert_eq!(predict(&[0.0], &[1.0], 0.0), 1);
assert_eq!(predict(&[1.0], &[1.0], 0.0), 1);
assert_eq!(predict(&[-1.0], &[1.0], 0.0), -1);
assert_eq!(predict(&[0.0], &[1.0], -1.0), -1);
let ragged: Vec<(Vec<f64>, i32)> = vec![
    (vec![1.0], 1),
    (vec![-1.0, -1.0], -1),
];
let ragged_model = train_perceptron(&ragged, 50, 0.1);
assert_eq!(ragged_model.weights.len(), 2);
assert_eq!(evaluate(&ragged_model, &ragged), 2);
let repeated = train_perceptron(&samples, 60, 0.1);
assert_eq!(model, repeated);
    assert!(crate::invariants::ensure(true).is_ok());
}
