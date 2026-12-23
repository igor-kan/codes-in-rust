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
fn test_prop_kmp_rs_d1223() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let h = b"aaaaaa";
    assert_eq!(crate::core::kmp_positions(h, b"aa").len(), 5);
}
