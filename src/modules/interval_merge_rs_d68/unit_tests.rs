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
fn test_unit_interval_merge_rs_d68() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::merge_intervals;
    use crate::types::Interval;
    let merged = merge_intervals(&[
        Interval { start: 1, end: 3 },
        Interval { start: 2, end: 6 },
        Interval { start: 8, end: 10 },
        Interval { start: 15, end: 18 },
    ]);
    assert_eq!(
        merged,
        vec![
            Interval { start: 1, end: 6 },
            Interval { start: 8, end: 10 },
            Interval { start: 15, end: 18 },
        ]
    );
    let touching = merge_intervals(&[
        Interval { start: 1, end: 2 },
        Interval { start: 2, end: 5 },
    ]);
    assert_eq!(touching, vec![Interval { start: 1, end: 5 }]);
    let invalid = merge_intervals(&[
        Interval { start: 4, end: 1 },
        Interval { start: 2, end: 3 },
    ]);
    assert_eq!(invalid, vec![Interval { start: 2, end: 3 }]);
    assert!(merge_intervals(&[]).is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
