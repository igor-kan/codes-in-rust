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
fn test_unit_job_sequencing_deadline_d71() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::schedule_jobs;
    use crate::types::JobSpec;
    let jobs = vec![
        JobSpec { deadline: 2, profit: 100 },
        JobSpec { deadline: 1, profit: 19 },
        JobSpec { deadline: 2, profit: 27 },
        JobSpec { deadline: 1, profit: 25 },
        JobSpec { deadline: 3, profit: 15 },
    ];
    let got = schedule_jobs(&jobs);
    assert_eq!(got.total_profit, 142);
    assert_eq!(got.count, 3);
    assert_eq!(got.slots, vec![2, 0, 4]);
    let same = schedule_jobs(&[
        JobSpec { deadline: 1, profit: 5 },
        JobSpec { deadline: 1, profit: 9 },
        JobSpec { deadline: 1, profit: 7 },
    ]);
    assert_eq!(same.total_profit, 9);
    assert_eq!(same.count, 1);
    let empty = schedule_jobs(&[]);
    assert_eq!(empty.total_profit, 0);
    assert_eq!(empty.count, 0);
    assert!(empty.slots.is_empty());
    let ignored = schedule_jobs(&[
        JobSpec { deadline: 0, profit: 10 },
        JobSpec { deadline: -2, profit: 100 },
    ]);
    assert_eq!(ignored.total_profit, 0);
    assert_eq!(ignored.count, 0);
    let clamped = schedule_jobs(&[
        JobSpec { deadline: 100, profit: 3 },
        JobSpec { deadline: 50, profit: 4 },
    ]);
    assert_eq!(clamped.total_profit, 7);
    assert_eq!(clamped.count, 2);
    assert_eq!(clamped.slots.len(), 2);
    assert!(crate::invariants::ensure(true).is_ok());
}
