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
fn test_unit_dsu_rollback_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut d = crate::core::RollbackDsu::new(5);
    d.union(0, 1);
    let snap = d.snapshot();
    d.union(1, 2);
    assert_eq!(d.components(), 3);
    d.rollback(snap);
    assert_eq!(d.components(), 4);
    assert_ne!(d.find(0), d.find(2));
    assert!(crate::invariants::ensure(true).is_ok());
}
