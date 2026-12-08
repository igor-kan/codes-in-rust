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
fn test_unit_cycle_sort_rs_d67() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::cycle_sort;
    let mut values = [5i64, 3, 1, 4, 2];
    let stats = cycle_sort(&mut values);
    assert_eq!(values, [1, 2, 3, 4, 5]);
    assert!(stats.writes > 0);
    let mut duplicates = [3i64, 1, 3, 2, 1];
    cycle_sort(&mut duplicates);
    assert_eq!(duplicates, [1, 1, 2, 3, 3]);
    let mut sorted = [1i64, 2, 3, 4];
    assert_eq!(cycle_sort(&mut sorted).writes, 0);
    let mut empty: [i64; 0] = [];
    let empty_stats = cycle_sort(&mut empty);
    assert_eq!(empty_stats.writes, 0);
    assert_eq!(empty_stats.cycles, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
