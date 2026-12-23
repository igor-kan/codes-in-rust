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
fn test_unit_rabin_karp_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::count_substring_rk(b"abracadabra", b"abra"), 2);
    assert!(crate::invariants::ensure(true).is_ok());
}
