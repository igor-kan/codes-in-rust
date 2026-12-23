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
fn test_unit_manacher_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::longest_palindrome(b"racecar").1, 7);
    assert_eq!(crate::core::longest_palindrome(b"cbbd"), (1, 2));
    assert!(crate::invariants::ensure(true).is_ok());
}
