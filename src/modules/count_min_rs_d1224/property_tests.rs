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
fn test_prop_count_min_rs_d1224() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut cm = crate::core::CountMin::new(4, 64);
    for k in 1u64..=30 { cm.add(k, k % 5 + 1); }
    for k in 1u64..=30 { assert!(cm.estimate(k) >= k % 5 + 1); }
}
