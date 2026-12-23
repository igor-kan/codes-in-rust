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
fn test_unit_id3_decision_tree_d73() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{leaf_count, predict, train_id3, tree_depth};
use crate::types::{DecisionTree, Sample};
let grid_data = vec![
    Sample { features: vec![0, 0], label: 0 },
    Sample { features: vec![0, 1], label: 1 },
    Sample { features: vec![1, 0], label: 2 },
    Sample { features: vec![1, 1], label: 3 },
];
let grid_tree = train_id3(&grid_data, 2, 5).unwrap();
assert_eq!(tree_depth(&grid_tree), 2);
assert_eq!(leaf_count(&grid_tree), 4);
for sample in &grid_data {
    assert_eq!(predict(&grid_tree, &sample.features), sample.label);
}
assert_eq!(predict(&grid_tree, &[2, 2]), 0);
let and_data = vec![
    Sample { features: vec![0, 0], label: 0 },
    Sample { features: vec![0, 1], label: 0 },
    Sample { features: vec![1, 0], label: 0 },
    Sample { features: vec![1, 1], label: 1 },
];
let and_tree = train_id3(&and_data, 2, 5).unwrap();
assert_eq!(leaf_count(&and_tree), 3);
assert_eq!(tree_depth(&and_tree), 2);
for sample in &and_data {
    assert_eq!(predict(&and_tree, &sample.features), sample.label);
}
let pure_data = vec![
    Sample { features: vec![0], label: 7 },
    Sample { features: vec![1], label: 7 },
    Sample { features: vec![2], label: 7 },
];
let pure_tree = train_id3(&pure_data, 1, 5).unwrap();
assert!(matches!(pure_tree, DecisionTree::Leaf { label: 7, count: 3 }));
assert_eq!(leaf_count(&pure_tree), 1);
assert_eq!(tree_depth(&pure_tree), 0);
assert_eq!(predict(&pure_tree, &[9]), 7);
let empty: Vec<Sample> = Vec::new();
assert!(train_id3(&empty, 2, 5).is_none());
let shallow = train_id3(&grid_data, 2, 0).unwrap();
assert!(matches!(shallow, DecisionTree::Leaf { label: 0, count: 4 }));
assert_eq!(predict(&shallow, &[0, 1]), 0);
let tie_data = vec![
    Sample { features: vec![0], label: 2 },
    Sample { features: vec![1], label: 1 },
];
let tie_tree = train_id3(&tie_data, 1, 0).unwrap();
assert!(matches!(tie_tree, DecisionTree::Leaf { label: 1, count: 2 }));
    assert!(crate::invariants::ensure(true).is_ok());
}
