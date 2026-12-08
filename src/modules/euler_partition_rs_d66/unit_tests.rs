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
fn test_unit_euler_partition_rs_d66() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{
        distinct_partition_count, distinct_partition_table, partition_count, partition_table_up_to,
    };
    let known = [1i64, 1, 2, 3, 5, 7, 11, 15, 22, 30, 42];
    for (n, &want) in known.iter().enumerate() {
        assert_eq!(partition_count(n), want, "p({n})");
    }
    let distinct = [1i64, 1, 1, 2, 2, 3, 4, 5, 6, 8, 10];
    for (n, &want) in distinct.iter().enumerate() {
        assert_eq!(distinct_partition_count(n), want, "q({n})");
    }
    let table = partition_table_up_to(10);
    assert_eq!(table.values.len(), 11);
    assert_eq!(table.values[10], 42);
    let dtable = distinct_partition_table(10);
    assert_eq!(dtable.values.len(), 11);
    assert_eq!(dtable.values[10], 10);
    assert_eq!(partition_table_up_to(0).values, vec![1]);
    assert!(crate::invariants::ensure(true).is_ok());
}
