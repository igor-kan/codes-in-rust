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
fn test_prop_naive_bayes_bernoulli_d73() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{predict_bernoulli_nb, train_bernoulli_nb, training_accuracy};
let mut seed: u64 = 730300;
for trial in 0..100 {
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let dimension = 1 + (seed % 4) as usize;
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let count = 2 + (seed % 8) as usize;
    let mut samples = Vec::with_capacity(count);
    for index in 0..count {
        let label = if index % 2 == 0 { 0 } else { 1 };
        samples.push((vec![label == 1; dimension], label));
    }
    let model = train_bernoulli_nb(&samples, dimension).unwrap();
    assert_eq!(model.classes, vec![0, 1], "trial {trial}");
    assert_eq!(model.class_counts.iter().sum::<usize>(), count);
    assert_eq!(model.feature_counts.len(), 2);
    assert_eq!(model.feature_count, dimension);
    assert_eq!(
        predict_bernoulli_nb(&model, &vec![true; dimension]),
        1,
        "trial {trial}"
    );
    assert_eq!(
        predict_bernoulli_nb(&model, &vec![false; dimension]),
        0,
        "trial {trial}"
    );
    for (features, label) in &samples {
        assert_eq!(predict_bernoulli_nb(&model, features), *label);
    }
    assert_eq!(training_accuracy(&model, &samples), count);
    let repeated = train_bernoulli_nb(&samples, dimension).unwrap();
    assert_eq!(model, repeated);
    let noisy_count = 1 + (seed % 12) as usize;
    let mut noisy = Vec::with_capacity(noisy_count);
    for _ in 0..noisy_count {
        let mut features = Vec::with_capacity(dimension);
        for _ in 0..dimension {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            features.push(seed % 2 == 0);
        }
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let label = (seed % 2) as i32;
        noisy.push((features, label));
    }
    let noisy_model = train_bernoulli_nb(&noisy, dimension).unwrap();
    for (features, _) in &noisy {
        let predicted = predict_bernoulli_nb(&noisy_model, features);
        assert!(predicted == 0 || predicted == 1);
    }
    let query = vec![true; dimension];
    assert_eq!(
        predict_bernoulli_nb(&noisy_model, &query),
        predict_bernoulli_nb(&noisy_model, &query)
    );
}
}
