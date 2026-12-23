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
fn test_unit_fenwick_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut bit = crate::core::FenwickTree::new(6);
    for (i, v) in [2i64, 1, 3, 4, 2, 5].iter().enumerate() { bit.add(i, *v); }
    assert_eq!(bit.prefix_sum(3), 10);
    assert_eq!(bit.lower_bound(6), 2);
    assert!(crate::invariants::ensure(true).is_ok());
}
