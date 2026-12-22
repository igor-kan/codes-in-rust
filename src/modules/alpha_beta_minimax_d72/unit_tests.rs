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
fn test_unit_alpha_beta_minimax_d72() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::alpha_beta_minimax;
    let leaf = alpha_beta_minimax(&[42], 0, true);
    assert_eq!(leaf.value, 42);
    assert_eq!(leaf.visited, 1);
    assert_eq!(leaf.pruned, 0);
    let pair_max = alpha_beta_minimax(&[3, 5], 1, true);
    assert_eq!(pair_max.value, 5);
    assert_eq!(pair_max.visited, 3);
    assert_eq!(pair_max.pruned, 0);
    let pair_min = alpha_beta_minimax(&[3, 5], 1, false);
    assert_eq!(pair_min.value, 3);
    let full = alpha_beta_minimax(&[3, 5, 6, 9], 2, true);
    assert_eq!(full.value, 6);
    assert_eq!(full.visited, 7);
    assert_eq!(full.pruned, 0);
    let cut = alpha_beta_minimax(&[10, 10, 5, 0], 2, true);
    assert_eq!(cut.value, 10);
    assert_eq!(cut.visited, 6);
    assert_eq!(cut.pruned, 1);
    let cut_min = alpha_beta_minimax(&[10, 10, 5, 0], 2, false);
    assert_eq!(cut_min.value, 5);
    let negative = alpha_beta_minimax(&[-5, -2, -8, -3], 2, true);
    assert_eq!(negative.value, -5);
    let shallow = alpha_beta_minimax(&[1, 2, 3], 2, true);
    assert_eq!(shallow.visited, 0);
    let empty = alpha_beta_minimax(&[], 0, true);
    assert_eq!(empty.visited, 0);
    let too_deep = alpha_beta_minimax(&[1], 25, true);
    assert_eq!(too_deep.visited, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
