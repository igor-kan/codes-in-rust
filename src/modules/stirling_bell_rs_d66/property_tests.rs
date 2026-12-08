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
fn test_prop_stirling_bell_rs_d66() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{bell_number, stirling_first_kind, stirling_second_kind};
    let choose = |n: usize, k: usize| -> i64 {
        if k > n {
            return 0;
        }
        let mut result = 1i64;
        for i in 1..=k {
            result = result * (n - k + i) as i64 / i as i64;
        }
        result
    };
    let pow = |base: usize, exponent: usize| -> i64 {
        let mut result = 1i64;
        for _ in 0..exponent {
            result *= base as i64;
        }
        result
    };
    let factorial = |n: usize| -> i64 {
        let mut result = 1i64;
        for i in 2..=n {
            result *= i as i64;
        }
        result
    };
    let surjections = |n: usize, k: usize| -> i64 {
        let mut total = 0i64;
        for j in 0..=k {
            let term = choose(k, j) * pow(k - j, n);
            if j % 2 == 0 {
                total += term;
            } else {
                total -= term;
            }
        }
        total
    };
    for n in 0..=8 {
        let mut row_sum = 0i64;
        for k in 0..=n {
            if k > 0 {
                assert_eq!(
                    stirling_second_kind(n, k),
                    surjections(n, k) / factorial(k),
                    "S({n},{k})"
                );
            }
            row_sum += stirling_first_kind(n, k);
        }
        assert_eq!(row_sum, factorial(n), "first-kind row {n}");
        let mut bell_sum = 0i64;
        for k in 0..=n {
            bell_sum += stirling_second_kind(n, k);
        }
        assert_eq!(bell_number(n), bell_sum, "B({n})");
    }
    let mut seed: u64 = 14142135;
    for trial in 0..40 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 21) as usize;
        let mut convolution = 0i64;
        for k in 0..=n {
            convolution += choose(n, k) * bell_number(k);
        }
        assert_eq!(convolution, bell_number(n + 1), "trial {trial}");
    }
}
