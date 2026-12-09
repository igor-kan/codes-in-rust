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
fn test_unit_knapsack01_dp_rs_d68() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::solve_knapsack;
    let plan = solve_knapsack(&[1, 3, 4, 5], &[1, 4, 5, 7], 7);
    assert_eq!(plan.value, 9);
    assert_eq!(plan.weight, 7);
    assert_eq!(plan.chosen, vec![1, 2]);
    let zero_capacity = solve_knapsack(&[2, 3], &[5, 6], 0);
    assert_eq!(zero_capacity.value, 0);
    assert!(zero_capacity.chosen.is_empty());
    let too_heavy = solve_knapsack(&[9], &[100], 5);
    assert_eq!(too_heavy.value, 0);
    let empty = solve_knapsack(&[], &[], 10);
    assert_eq!(empty.value, 0);
    assert_eq!(empty.weight, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
