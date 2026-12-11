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
fn test_unit_ternary_search_rs_d69() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::ternary_search_max;
    let peak = ternary_search_max(&[1, 2, 3, 2, 1]);
    assert_eq!(peak.index, 2);
    assert_eq!(peak.value, 3);
    let ascending = ternary_search_max(&[1, 2, 3, 4]);
    assert_eq!(ascending.index, 3);
    assert_eq!(ascending.value, 4);
    let descending = ternary_search_max(&[9, 8, 7]);
    assert_eq!(descending.index, 0);
    assert_eq!(descending.value, 9);
    let single = ternary_search_max(&[42]);
    assert_eq!(single.index, 0);
    assert_eq!(single.value, 42);
    let empty = ternary_search_max(&[]);
    assert_eq!(empty.index, -1);
    assert_eq!(empty.value, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
