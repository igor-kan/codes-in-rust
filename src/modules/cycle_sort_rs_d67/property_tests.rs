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
fn test_prop_cycle_sort_rs_d67() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::cycle_sort;
    let reference = |values: &[i64]| -> Vec<i64> {
        let mut out = values.to_vec();
        for i in 1..out.len() {
            let key = out[i];
            let mut j = i;
            while j > 0 && out[j - 1] > key {
                out[j] = out[j - 1];
                j -= 1;
            }
            out[j] = key;
        }
        out
    };
    let mut seed: u64 = 424242;
    for trial in 0..150 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 40) as usize;
        let mut values = vec![0i64; n];
        for value in values.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *value = (seed % 21) as i64 - 10;
        }
        let original = values.clone();
        let stats = cycle_sort(&mut values);
        assert_eq!(values, reference(&original), "trial {trial}");
        let sum: i64 = values.iter().sum();
        let original_sum: i64 = original.iter().sum();
        assert_eq!(sum, original_sum, "trial {trial}");
        assert!(stats.writes <= n * n, "trial {trial} writes bound");
    }
}
