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
fn test_unit_optimal_word_wrap_rs_d66() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::optimal_word_wrap;
    let result = optimal_word_wrap(&[3, 2, 2, 5], 6);
    assert_eq!(result.cost, 10);
    assert_eq!(result.breaks, vec![0, 1, 3]);
    let single = optimal_word_wrap(&[4], 10);
    assert_eq!(single.cost, 0);
    assert_eq!(single.breaks, vec![0]);
    assert_eq!(optimal_word_wrap(&[2, 2], 5).cost, 0);
    assert_eq!(optimal_word_wrap(&[1, 1, 1, 1], 3).cost, 0);
    assert_eq!(optimal_word_wrap(&[5, 1], 4).cost, -1);
    let empty = optimal_word_wrap(&[], 5);
    assert_eq!(empty.cost, 0);
    assert!(empty.breaks.is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
