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
fn test_prop_lis_patience_rs_d1224() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    assert_eq!(crate::core::lis_length(&[5, 4, 3, 2, 1]), 1);
    assert_eq!(crate::core::lis_length(&[1, 2, 3, 4, 5]), 5);
}
