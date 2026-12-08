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
fn test_unit_binary_gcd_rs_d67() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::binary_gcd;
    assert_eq!(binary_gcd(48, 18), 6);
    assert_eq!(binary_gcd(18, 48), 6);
    assert_eq!(binary_gcd(0, 5), 5);
    assert_eq!(binary_gcd(5, 0), 5);
    assert_eq!(binary_gcd(0, 0), 0);
    assert_eq!(binary_gcd(17, 13), 1);
    assert_eq!(binary_gcd(1024, 256), 256);
    assert_eq!(binary_gcd(-12, 18), 6);
    assert_eq!(binary_gcd(1000000000, 750000000), 250000000);
    assert!(crate::invariants::ensure(true).is_ok());
}
