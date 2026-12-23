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
fn test_unit_kmp_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::kmp_positions(b"ababaababa", b"aba"), vec![0, 2, 5, 7]);
    assert!(crate::invariants::ensure(true).is_ok());
}
