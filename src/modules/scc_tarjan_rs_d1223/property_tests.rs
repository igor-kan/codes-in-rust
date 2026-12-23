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
fn test_prop_scc_tarjan_rs_d1223() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let (cnt, _) = crate::core::tarjan_scc(4, &[(0,1),(1,2),(2,3)]);
    assert_eq!(cnt, 4);
}
