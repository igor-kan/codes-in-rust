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
fn test_prop_patience_lis_rs_d63() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed: u64 = 0x2545f4914f6cdd1d;
    let mut vals: Vec<i64> = Vec::new();
    for _ in 0..64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        vals.push(((seed >> 33) % 201) as i64 - 100);
    }
    let sol = crate::core::longest_increasing(&vals);
    let n = vals.len();
    let mut dp = vec![1usize; n];
    let mut best = 0usize;
    for i in 0..n {
        for j in 0..i {
            if vals[j] < vals[i] && dp[j] + 1 > dp[i] {
                dp[i] = dp[j] + 1;
            }
        }
        if dp[i] > best {
            best = dp[i];
        }
    }
    assert_eq!(sol.length, best);
    assert_eq!(sol.indices.len(), sol.length);
    for pair in sol.indices.windows(2) {
        assert!(pair[0] < pair[1]);
        assert!(vals[pair[0]] < vals[pair[1]]);
    }
    if let Some(&last) = sol.indices.last() {
        assert!(last < n);
    }
}
