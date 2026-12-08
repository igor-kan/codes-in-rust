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
fn test_unit_stirling_bell_rs_d66() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{
        bell_number, second_kind_triangle, stirling_first_kind, stirling_second_kind,
    };
    assert_eq!(stirling_second_kind(4, 2), 7);
    assert_eq!(stirling_second_kind(5, 3), 25);
    assert_eq!(stirling_second_kind(6, 3), 90);
    assert_eq!(stirling_second_kind(0, 0), 1);
    assert_eq!(stirling_second_kind(3, 4), 0);
    assert_eq!(stirling_first_kind(4, 2), 11);
    assert_eq!(stirling_first_kind(5, 1), 24);
    assert_eq!(stirling_first_kind(6, 3), 225);
    let bells = [1i64, 1, 2, 5, 15, 52, 203];
    for (n, &want) in bells.iter().enumerate() {
        assert_eq!(bell_number(n), want, "B({n})");
    }
    let triangle = second_kind_triangle(5);
    assert_eq!(triangle.rows.len(), 6);
    assert_eq!(triangle.rows[5].len(), 6);
    assert_eq!(triangle.rows[5][3], 25);
    assert!(crate::invariants::ensure(true).is_ok());
}
