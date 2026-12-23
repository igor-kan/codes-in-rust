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
fn test_unit_toposort_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::lex_topo_sort(4, &[(2,3),(0,3),(1,2)]), Some(vec![0,1,2,3]));
    assert!(crate::invariants::ensure(true).is_ok());
}
