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
fn test_unit_min_coin_change_dp_d70() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::min_coins;
    let classic = min_coins(&[1, 2, 5], 11);
    assert!(classic.feasible);
    assert_eq!(classic.coins, 3);
    let impossible = min_coins(&[2], 3);
    assert!(!impossible.feasible);
    assert_eq!(impossible.coins, 0);
    let zero = min_coins(&[1], 0);
    assert!(zero.feasible);
    assert_eq!(zero.coins, 0);
    assert_eq!(min_coins(&[2, 5], 7).coins, 2);
    assert_eq!(min_coins(&[5], 5).coins, 1);
    assert!(!min_coins(&[], 4).feasible);
    assert!(!min_coins(&[1], -3).feasible);
    assert!(crate::invariants::ensure(true).is_ok());
}
