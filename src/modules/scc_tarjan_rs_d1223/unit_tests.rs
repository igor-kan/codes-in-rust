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
fn test_unit_scc_tarjan_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let (cnt, lbl) = crate::core::tarjan_scc(5, &[(0,1),(1,2),(2,0),(1,3),(3,4),(4,3)]);
    assert_eq!(cnt, 2);
    assert_eq!(lbl[0], lbl[2]);
    assert_ne!(lbl[0], lbl[3]);
    assert!(crate::invariants::ensure(true).is_ok());
}
