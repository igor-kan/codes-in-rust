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
fn test_unit_naive_bayes_bernoulli_d73() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{predict_bernoulli_nb, train_bernoulli_nb, training_accuracy};
use crate::types::BernoulliNbModel;
let samples: Vec<(Vec<bool>, i32)> = vec![
    (vec![true, true], 1),
    (vec![true, false], 1),
    (vec![false, false], 0),
    (vec![false, true], 0),
];
let model: BernoulliNbModel = train_bernoulli_nb(&samples, 2).unwrap();
assert_eq!(model.classes, vec![0, 1]);
assert_eq!(model.class_counts, vec![2, 2]);
assert_eq!(model.feature_counts, vec![vec![0, 1], vec![2, 1]]);
assert_eq!(predict_bernoulli_nb(&model, &[true, false]), 1);
assert_eq!(predict_bernoulli_nb(&model, &[true, true]), 1);
assert_eq!(predict_bernoulli_nb(&model, &[false, true]), 0);
assert_eq!(predict_bernoulli_nb(&model, &[false, false]), 0);
assert_eq!(predict_bernoulli_nb(&model, &[true]), 1);
assert_eq!(predict_bernoulli_nb(&model, &[]), 0);
let repeated = train_bernoulli_nb(&samples, 2).unwrap();
assert_eq!(model, repeated);
let empty: Vec<(Vec<bool>, i32)> = Vec::new();
assert!(train_bernoulli_nb(&empty, 2).is_none());
assert!(train_bernoulli_nb(&samples, 0).is_none());
let unsorted: Vec<(Vec<bool>, i32)> = vec![
    (vec![true], 5),
    (vec![false], 2),
];
let unsorted_model = train_bernoulli_nb(&unsorted, 1).unwrap();
assert_eq!(unsorted_model.classes, vec![2, 5]);
assert_eq!(predict_bernoulli_nb(&unsorted_model, &[true]), 5);
assert_eq!(predict_bernoulli_nb(&unsorted_model, &[false]), 2);
let single_class: Vec<(Vec<bool>, i32)> = vec![
    (vec![true], 1),
    (vec![false], 1),
];
let single_model = train_bernoulli_nb(&single_class, 1).unwrap();
assert_eq!(predict_bernoulli_nb(&single_model, &[true]), 1);
assert_eq!(predict_bernoulli_nb(&single_model, &[false]), 1);
let tie: Vec<(Vec<bool>, i32)> = vec![
    (vec![true], 1),
    (vec![true], -1),
];
let tie_model = train_bernoulli_nb(&tie, 1).unwrap();
assert_eq!(tie_model.classes, vec![-1, 1]);
assert_eq!(predict_bernoulli_nb(&tie_model, &[true]), -1);
assert_eq!(training_accuracy(&model, &samples), 4);
    assert!(crate::invariants::ensure(true).is_ok());
}
