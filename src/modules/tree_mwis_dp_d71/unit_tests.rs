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
fn test_unit_tree_mwis_dp_d71() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::max_weight_independent_set;
    let empty = max_weight_independent_set(&[], &[]);
    assert_eq!(empty.weight, 0);
    assert!(empty.chosen.is_empty());
    let single = max_weight_independent_set(&[5], &[]);
    assert_eq!(single.weight, 5);
    assert_eq!(single.chosen, vec![true]);
    let path = max_weight_independent_set(&[1, 2, 3, 4], &[(0, 1), (1, 2), (2, 3)]);
    assert_eq!(path.weight, 6);
    assert_eq!(path.chosen, vec![false, true, false, true]);
    let star = max_weight_independent_set(&[10, 6, 6, 6], &[(0, 1), (0, 2), (0, 3)]);
    assert_eq!(star.weight, 18);
    assert!(!star.chosen[0]);
    let endpoints = max_weight_independent_set(&[3, 2, 3], &[(0, 1), (1, 2)]);
    assert_eq!(endpoints.weight, 6);
    assert_eq!(endpoints.chosen, vec![true, false, true]);
    let negative = max_weight_independent_set(&[-1, -2, -3], &[(0, 1), (1, 2)]);
    assert_eq!(negative.weight, 0);
    assert!(negative.chosen.iter().all(|&c| !c));
    let forest = max_weight_independent_set(&[1, 2, 3], &[]);
    assert_eq!(forest.weight, 6);
    assert!(crate::invariants::ensure(true).is_ok());
}
