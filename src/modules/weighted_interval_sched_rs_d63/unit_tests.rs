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
fn test_unit_weighted_interval_sched_rs_d63() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let intervals = [
        crate::types::Interval { start: 1, end: 3, weight: 50 },
        crate::types::Interval { start: 2, end: 5, weight: 20 },
        crate::types::Interval { start: 4, end: 7, weight: 30 },
        crate::types::Interval { start: 6, end: 9, weight: 40 },
    ];
    let schedule = crate::core::max_weight_schedule(&intervals);
    assert_eq!(schedule.total_weight, 90);
    assert_eq!(schedule.chosen, vec![0, 3]);
    assert_eq!(crate::core::max_weight_schedule(&[]).total_weight, 0);
    let touching = crate::core::max_weight_schedule(&[
        crate::types::Interval { start: 0, end: 2, weight: 5 },
        crate::types::Interval { start: 2, end: 4, weight: 7 },
    ]);
    assert_eq!(touching.total_weight, 12);
    assert_eq!(touching.chosen, vec![0, 1]);
    let negative = crate::core::max_weight_schedule(&[
        crate::types::Interval { start: 0, end: 1, weight: -4 },
    ]);
    assert_eq!(negative.total_weight, 0);
    assert!(negative.chosen.is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
