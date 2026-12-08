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
fn test_prop_euler_partition_rs_d66() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{distinct_partition_count, partition_count};
    let unbounded = |n: usize| -> i64 {
        let mut dp = vec![0i64; n + 1];
        dp[0] = 1;
        for part in 1..=n {
            for sum in part..=n {
                dp[sum] += dp[sum - part];
            }
        }
        dp[n]
    };
    let odd_parts = |n: usize| -> i64 {
        let mut dp = vec![0i64; n + 1];
        dp[0] = 1;
        let mut part = 1usize;
        while part <= n {
            for sum in part..=n {
                dp[sum] += dp[sum - part];
            }
            part += 2;
        }
        dp[n]
    };
    for n in 0..=45 {
        assert_eq!(partition_count(n), unbounded(n), "p({n})");
        assert_eq!(distinct_partition_count(n), odd_parts(n), "q({n})");
    }
    let mut seed: u64 = 16180339;
    for trial in 0..30 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 46) as usize;
        assert_eq!(partition_count(n), unbounded(n), "trial {trial} n={n}");
    }
}
