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
fn test_unit_lca_binary_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let tr = crate::core::TreeLca::new(5, &[(0,1,3),(0,2,4),(1,3,5),(1,4,2)]);
    assert_eq!(tr.lca(3, 4), 1);
    assert_eq!(tr.path_dist(3, 2), 12);
    assert!(crate::invariants::ensure(true).is_ok());
}
