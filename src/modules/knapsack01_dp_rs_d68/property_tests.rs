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
fn test_prop_knapsack01_dp_rs_d68() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::solve_knapsack;
    let brute = |weights: &[usize], values: &[i64], cap: usize| -> i64 {
        let n = weights.len().min(values.len());
        let mut best = 0i64;
        for mask in 0..(1usize << n) {
            let mut w = 0usize;
            let mut v = 0i64;
            for i in 0..n {
                if mask & (1usize << i) != 0 {
                    w += weights[i];
                    v += values[i];
                }
            }
            if w <= cap && v > best {
                best = v;
            }
        }
        best
    };
    let mut seed: u64 = 42424268;
    for trial in 0..150 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 11) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cap = (seed % 21) as usize;
        let mut weights = vec![0usize; n];
        let mut values = vec![0i64; n];
        for i in 0..n {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            weights[i] = 1 + (seed % 9) as usize;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            values[i] = (seed % 20) as i64;
        }
        let plan = solve_knapsack(&weights, &values, cap);
        assert_eq!(plan.value, brute(&weights, &values, cap), "trial {trial} value");
        let mut summed_weight = 0usize;
        let mut summed_value = 0i64;
        let mut previous: Option<usize> = None;
        for &index in &plan.chosen {
            assert!(index < n, "trial {trial} index bound");
            if let Some(prev) = previous {
                assert!(prev < index, "trial {trial} order");
            }
            previous = Some(index);
            summed_weight += weights[index];
            summed_value += values[index];
        }
        assert!(summed_weight <= cap, "trial {trial} capacity");
        assert_eq!(summed_weight as i64, plan.weight, "trial {trial} weight");
        assert_eq!(summed_value, plan.value, "trial {trial} value sum");
    }
}
