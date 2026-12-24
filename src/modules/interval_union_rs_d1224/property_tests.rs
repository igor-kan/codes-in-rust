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
fn test_prop_interval_union_rs_d1224() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::types::Span;
    let m = crate::core::merge_spans(vec![Span { lo: 5, hi: 7 }, Span { lo: 1, hi: 3 }, Span { lo: 2, hi: 6 }]);
    assert_eq!(m, vec![Span { lo: 1, hi: 7 }]);
}
