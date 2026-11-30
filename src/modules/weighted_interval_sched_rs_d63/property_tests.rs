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
fn test_prop_weighted_interval_sched_rs_d63() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed: u64 = 0x1234_5678_9abc_def0;
    let mut intervals: Vec<crate::types::Interval> = Vec::new();
    for _ in 0..9 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let start = ((seed >> 8) % 7) as i64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let length = 1 + ((seed >> 11) % 3) as i64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let weight = ((seed >> 13) % 25) as i64;
        intervals.push(crate::types::Interval { start, end: start + length, weight });
    }
    let schedule = crate::core::max_weight_schedule(&intervals);
    let n = intervals.len();
    let mut best = 0i64;
    for mask in 0usize..(1usize << n) {
        let mut valid = true;
        for i in 0..n {
            if mask & (1usize << i) == 0 {
                continue;
            }
            for j in (i + 1)..n {
                if mask & (1usize << j) == 0 {
                    continue;
                }
                if intervals[i].start < intervals[j].end && intervals[j].start < intervals[i].end {
                    valid = false;
                }
            }
        }
        if valid {
            let mut total = 0i64;
            for i in 0..n {
                if mask & (1usize << i) != 0 {
                    total += intervals[i].weight;
                }
            }
            if total > best {
                best = total;
            }
        }
    }
    assert_eq!(schedule.total_weight, best);
    let mut chosen: Vec<&crate::types::Interval> = schedule.chosen.iter().map(|&i| &intervals[i]).collect();
    chosen.sort_by_key(|interval| interval.start);
    for pair in chosen.windows(2) {
        assert!(pair[0].end <= pair[1].start);
    }
}
