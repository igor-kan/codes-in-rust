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
fn test_prop_interval_merge_rs_d68() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::merge_intervals;
    use crate::types::Interval;
    let mut seed: u64 = 2468013;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 9) as usize;
        let mut intervals = Vec::with_capacity(n);
        for _ in 0..n {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let start = (seed % 21) as i64 - 10;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let end = (seed % 21) as i64 - 10;
            intervals.push(Interval { start, end });
        }
        let merged = merge_intervals(&intervals);
        for pair in merged.windows(2) {
            assert!(pair[0].end < pair[1].start, "trial {trial} disjoint");
        }
        for iv in &merged {
            assert!(iv.start <= iv.end, "trial {trial} valid output");
        }
        let covers = |list: &[Interval], point: i64| -> bool {
            list.iter().any(|iv| iv.start <= iv.end && iv.start <= point && point <= iv.end)
        };
        for point in -12..=12i64 {
            let from_input = covers(&intervals, point);
            let from_output = covers(&merged, point);
            assert_eq!(from_output, from_input, "trial {trial} point {point}");
        }
        let idempotent = merge_intervals(&merged);
        assert_eq!(idempotent, merged, "trial {trial} idempotence");
    }
}
