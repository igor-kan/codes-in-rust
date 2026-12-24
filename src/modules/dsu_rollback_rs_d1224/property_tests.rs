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
fn test_prop_dsu_rollback_rs_d1224() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut d = crate::core::RollbackDsu::new(6);
    let s0 = d.snapshot();
    d.union(0, 1); d.union(2, 3); d.union(0, 3);
    d.rollback(s0);
    assert_eq!(d.components(), 6);
}
