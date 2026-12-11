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
fn test_prop_ternary_search_rs_d69() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::ternary_search_max;
    let mut seed: u64 = 690400;
    for trial in 0..300 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 1 + (seed % 40) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let peak = (seed % n as u64) as usize;
        let mut values = vec![0i64; n];
        values[peak] = (n + 10) as i64;
        for i in (0..peak).rev() {
            values[i] = values[i + 1] - 1;
        }
        for i in peak + 1..n {
            values[i] = values[i - 1] - 1;
        }
        let result = ternary_search_max(&values);
        assert_eq!(result.index, peak as isize, "trial {trial} index");
        assert_eq!(result.value, values[peak], "trial {trial} value");
        for &v in &values {
            assert!(result.value >= v, "trial {trial} maximal");
        }
    }
}
