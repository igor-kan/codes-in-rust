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
fn test_prop_id3_decision_tree_d73() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{leaf_count, predict, train_id3, tree_depth};
use crate::types::{DecisionTree, Sample};
let mut seed: u64 = 730100;
for trial in 0..120 {
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let count = 1 + (seed % 15) as usize;
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let first = (seed % 3) as u8;
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let second = (seed % 3) as u8;
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let label = (seed % 2) as u8;
        samples.push(Sample {
            features: vec![first, second],
            label,
        });
    }
    let tree: DecisionTree = train_id3(&samples, 2, 3).unwrap();
    let repeated = train_id3(&samples, 2, 3).unwrap();
    assert_eq!(tree, repeated, "trial {trial} determinism");
    assert!(tree_depth(&tree) <= 3);
    let leaves = leaf_count(&tree);
    assert!(leaves >= 1 && leaves <= samples.len());
    let mut counts = [0usize; 2];
    for sample in &samples {
        counts[sample.label as usize] += 1;
        let predicted = predict(&tree, &sample.features);
        assert!(predicted <= 1);
    }
    let baseline = counts[0].max(counts[1]);
    let correct = samples
        .iter()
        .filter(|s| predict(&tree, &s.features) == s.label)
        .count();
    assert!(correct >= baseline, "trial {trial} accuracy below baseline");
    let mut function_samples = Vec::new();
    for combination in 0..4u8 {
        let first = combination & 1;
        let second = (combination >> 1) & 1;
        function_samples.push(Sample {
            features: vec![first, second],
            label: first & second,
        });
    }
    let function_tree = train_id3(&function_samples, 2, 4).unwrap();
    for sample in &function_samples {
        assert_eq!(predict(&function_tree, &sample.features), sample.label);
    }
    assert!(leaf_count(&function_tree) <= 4);
}
}
