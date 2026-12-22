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
fn test_unit_pollard_pm1_factor_d72() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::pollard_pm1_factor;
    let one = pollard_pm1_factor(1, 64);
    assert_eq!(one.factor, None);
    assert_eq!(one.steps, 0);
    let four = pollard_pm1_factor(4, 64);
    assert_eq!(four.factor, Some(2));
    assert_eq!(four.steps, 0);
    let nine = pollard_pm1_factor(9, 16);
    assert_eq!(nine.factor, Some(3));
    assert_eq!(nine.steps, 1);
    let fifteen = pollard_pm1_factor(15, 16);
    assert_eq!(fifteen.factor, Some(3));
    let smooth = pollard_pm1_factor(299, 64);
    assert_eq!(smooth.factor, Some(13));
    assert_eq!(smooth.steps, 3);
    let square = pollard_pm1_factor(25, 16);
    assert_eq!(square.factor, Some(5));
    assert_eq!(square.steps, 3);
    let prime = pollard_pm1_factor(101, 32);
    assert!(prime.factor.is_none());
    let tiny_bound = pollard_pm1_factor(299, 1);
    assert!(tiny_bound.factor.is_none());
    assert_eq!(tiny_bound.steps, 0);
    let semiprime = pollard_pm1_factor(8051, 64);
    assert_eq!(semiprime.factor, Some(97));
    assert!(crate::invariants::ensure(true).is_ok());
}
