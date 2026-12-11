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
fn test_unit_extended_gcd_rs_d69() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::extended_gcd;
    let basic = extended_gcd(30, 18);
    assert_eq!(basic.gcd, 6);
    assert_eq!(30 * basic.x + 18 * basic.y, 6);
    let coprime = extended_gcd(13, 17);
    assert_eq!(coprime.gcd, 1);
    assert_eq!(13 * coprime.x + 17 * coprime.y, 1);
    let negative = extended_gcd(-4, 6);
    assert_eq!(negative.gcd, 2);
    assert_eq!(-4 * negative.x + 6 * negative.y, 2);
    let left_zero = extended_gcd(0, 5);
    assert_eq!(left_zero.gcd, 5);
    let right_zero = extended_gcd(7, 0);
    assert_eq!(right_zero.gcd, 7);
    let both_zero = extended_gcd(0, 0);
    assert_eq!(both_zero.gcd, 0);
    assert_eq!(both_zero.x, 1);
    assert_eq!(both_zero.y, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
