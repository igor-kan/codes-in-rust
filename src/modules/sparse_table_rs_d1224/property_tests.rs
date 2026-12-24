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
fn test_prop_sparse_table_rs_d1224() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let a = [14i64, 9, 22, 4, 17, 6, 11, 2];
    let rmq = crate::core::SparseRmq::new(&a);
    for l in 0..a.len() {
        for r in l..a.len() {
            assert_eq!(rmq.query(l, r), *a[l..=r].iter().min().unwrap());
        }
    }
}
