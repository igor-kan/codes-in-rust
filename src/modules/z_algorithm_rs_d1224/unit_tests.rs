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
fn test_unit_z_algorithm_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::z_find_all(b"ababcababa", b"aba"), vec![0, 5, 7]);
    assert!(crate::invariants::ensure(true).is_ok());
}
