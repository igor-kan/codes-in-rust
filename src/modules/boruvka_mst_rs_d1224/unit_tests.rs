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
fn test_unit_boruvka_mst_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::boruvka_mst(4, &[(0,1,1),(1,2,2),(2,3,3),(0,3,10),(0,2,5)]), 6);
    assert!(crate::invariants::ensure(true).is_ok());
}
