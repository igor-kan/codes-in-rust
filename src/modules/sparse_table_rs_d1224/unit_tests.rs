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
fn test_unit_sparse_table_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let rmq = crate::core::SparseRmq::new(&[5, 2, 8, 1, 9, 3, 7]);
    assert_eq!(rmq.query(0, 2), 2);
    assert_eq!(rmq.query(2, 6), 1);
    assert!(crate::invariants::ensure(true).is_ok());
}
