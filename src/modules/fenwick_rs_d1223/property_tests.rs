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
fn test_prop_fenwick_rs_d1223() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut bit = crate::core::FenwickTree::new(8);
    for i in 0..8 { bit.add(i, 1); }
    assert_eq!(bit.prefix_sum(7), 8);
    assert_eq!(bit.lower_bound(5), 4);
}
