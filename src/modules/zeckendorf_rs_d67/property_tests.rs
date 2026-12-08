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
fn test_prop_zeckendorf_rs_d67() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{fibonacci_table, zeckendorf_represent};
    for n in 0..=400i64 {
        let form = zeckendorf_represent(n);
        assert_eq!(form.total, n);
        let fib = fibonacci_table(n);
        let mut sum = 0i64;
        let mut prev: isize = -2;
        for &index in &form.indices {
            assert!(index < fib.len(), "n={n} index={index}");
            assert!((index as isize) - prev >= 2, "n={n} consecutive indices");
            prev = index as isize;
            sum += fib[index];
        }
        assert_eq!(sum, n);
    }
    let mut seed: u64 = 777001;
    for trial in 0..100 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 1_000_000) as i64;
        assert_eq!(zeckendorf_represent(n).total, n, "trial {trial}");
    }
}
