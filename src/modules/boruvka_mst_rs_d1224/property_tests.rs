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
fn test_prop_boruvka_mst_rs_d1224() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    assert_eq!(crate::core::boruvka_mst(5, &[(0,1,4),(1,2,4),(2,3,4),(3,4,4),(0,4,4)]), 16);
}
