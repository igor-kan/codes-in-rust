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
fn test_prop_lca_binary_rs_d1223() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let tr = crate::core::TreeLca::new(4, &[(0,1,2),(1,2,3),(2,3,4)]);
    assert_eq!(tr.path_dist(0, 3), tr.path_dist(3, 0));
    assert_eq!(tr.path_dist(0, 3), 9);
}
