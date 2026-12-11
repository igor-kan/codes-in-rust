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
fn test_unit_next_permutation_rs_d69() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::next_permutation;
    let ascending = next_permutation(&[1, 2, 3]);
    assert!(ascending.changed);
    assert_eq!(ascending.values, vec![1, 3, 2]);
    let descending = next_permutation(&[3, 2, 1]);
    assert!(!descending.changed);
    assert_eq!(descending.values, vec![3, 2, 1]);
    let duplicated = next_permutation(&[1, 1, 5]);
    assert!(duplicated.changed);
    assert_eq!(duplicated.values, vec![1, 5, 1]);
    let pivot = next_permutation(&[1, 3, 2]);
    assert!(pivot.changed);
    assert_eq!(pivot.values, vec![2, 1, 3]);
    let single = next_permutation(&[7]);
    assert!(!single.changed);
    assert_eq!(single.values, vec![7]);
    let empty = next_permutation(&[]);
    assert!(!empty.changed);
    assert!(empty.values.is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
