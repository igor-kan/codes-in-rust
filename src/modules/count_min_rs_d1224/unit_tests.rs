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
fn test_unit_count_min_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut cm = crate::core::CountMin::new(4, 64);
    cm.add(42, 5); cm.add(99, 2); cm.add(42, 3);
    assert!(cm.estimate(42) >= 8);
    assert!(crate::invariants::ensure(true).is_ok());
}
