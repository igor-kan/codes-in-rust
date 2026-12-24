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
fn test_unit_lis_patience_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::lis_length(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
    assert!(crate::invariants::ensure(true).is_ok());
}
