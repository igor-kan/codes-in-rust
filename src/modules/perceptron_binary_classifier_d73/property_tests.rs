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
fn test_prop_perceptron_binary_classifier_d73() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{evaluate, predict, train_perceptron};
use crate::types::Perceptron;
let mut seed: u64 = 730200;
for trial in 0..80 {
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let count = 4 + (seed % 9) as usize;
    let mut samples: Vec<(Vec<f64>, i32)> = Vec::with_capacity(count);
    for index in 0..count {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let magnitude = ((seed % 3) + 1) as f64;
        let first = if index % 2 == 0 { magnitude } else { -magnitude };
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let second = ((seed % 9) as i64 - 4) as f64;
        let label = if first > 0.0 { 1 } else { -1 };
        samples.push((vec![first, second], label));
    }
    let model: Perceptron = train_perceptron(&samples, 40, 0.1);
    assert_eq!(model.weights.len(), 2);
    assert_eq!(evaluate(&model, &samples), count, "trial {trial}");
    assert!(model.updates > 0);
    for (features, label) in &samples {
        let target = if *label >= 0 { 1 } else { -1 };
        assert_eq!(predict(features, &model.weights, model.bias), target);
    }
    let repeated = train_perceptron(&samples, 40, 0.1);
    assert_eq!(model, repeated);
    let scaled: Vec<(Vec<f64>, i32)> = samples
        .iter()
        .map(|(features, label)| {
            let doubled: Vec<f64> = features.iter().map(|v| v * 2.0).collect();
            (doubled, *label)
        })
        .collect();
    let scaled_model = train_perceptron(&scaled, 40, 0.1);
    assert_eq!(evaluate(&scaled_model, &scaled), count);
}
}
