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
fn test_unit_knapsack_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::knapsack_01(5, &[(1,10),(2,15),(3,40),(4,50)]), 60);
    assert!(crate::invariants::ensure(true).is_ok());
}
