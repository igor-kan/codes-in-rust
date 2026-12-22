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
fn test_prop_boolean_parenthesization_dp_d72() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::count_parenthesizations;
    let catalan = |n: usize| -> u64 {
        let mut dp = vec![0u64; n + 1];
        dp[0] = 1;
        for i in 1..=n {
            for j in 0..i {
                dp[i] = dp[i].saturating_add(dp[j].saturating_mul(dp[i - 1 - j]));
            }
        }
        dp[n]
    };
    let mut seed: u64 = 720500;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 1 + (seed % 8) as usize;
        let mut values = vec![false; n];
        for slot in values.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = seed % 2 == 0;
        }
        let symbols = ['&', '|', '^'];
        let mut ops = Vec::with_capacity(n - 1);
        for _ in 0..(n - 1) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ops.push(symbols[(seed % 3) as usize]);
        }
        let got = count_parenthesizations(&values, &ops);
        let expected_total = catalan(n - 1);
        assert_eq!(got.total_count, expected_total, "trial {trial} catalan total");
        assert_eq!(
            got.total_count,
            got.true_count + got.false_count,
            "trial {trial} partition"
        );
        assert!(got.true_count <= expected_total, "trial {trial} true bound");
        let again = count_parenthesizations(&values, &ops);
        assert_eq!(again, got, "trial {trial} deterministic");
    }
    for n in 1..=8usize {
        let all_true = vec![true; n];
        let all_and = vec!['&'; n - 1];
        let got = count_parenthesizations(&all_true, &all_and);
        assert_eq!(got.true_count, catalan(n - 1), "all-true size {n}");
        assert_eq!(got.false_count, 0, "all-true false size {n}");
        let all_false = vec![false; n];
        let all_or = vec!['|'; n - 1];
        let got_false = count_parenthesizations(&all_false, &all_or);
        assert_eq!(got_false.false_count, catalan(n - 1), "all-false size {n}");
    }
}
