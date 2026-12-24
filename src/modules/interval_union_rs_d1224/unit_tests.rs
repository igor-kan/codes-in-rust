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
fn test_unit_interval_union_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::types::Span;
    let m = crate::core::merge_spans(vec![Span { lo: 1, hi: 3 }, Span { lo: 2, hi: 6 }, Span { lo: 8, hi: 10 }]);
    assert_eq!(m, vec![Span { lo: 1, hi: 6 }, Span { lo: 8, hi: 10 }]);
    assert!(crate::invariants::ensure(true).is_ok());
}
