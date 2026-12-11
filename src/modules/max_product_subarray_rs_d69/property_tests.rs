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
fn test_prop_max_product_subarray_rs_d69() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::max_product_subarray;
    fn brute(values: &[i64]) -> i64 {
        if values.is_empty() {
            return 0;
        }
        let mut best = values[0];
        for start in 0..values.len() {
            let mut product = 1i64;
            for end in start..values.len() {
                product *= values[end];
                if product > best {
                    best = product;
                }
            }
        }
        best
    }
    let mut seed: u64 = 690100;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 9) as usize;
        let mut values = vec![0i64; n];
        let mut max_element: Option<i64> = None;
        for slot in values.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = (seed % 5) as i64 - 2;
            max_element = Some(match max_element {
                Some(m) => m.max(*slot),
                None => *slot,
            });
        }
        let got = max_product_subarray(&values);
        assert_eq!(got, brute(&values), "trial {trial} product");
        if let Some(m) = max_element {
            assert!(got >= m, "trial {trial} lower bound");
        }
        let reversed: Vec<i64> = values.iter().rev().copied().collect();
        assert_eq!(max_product_subarray(&reversed), got, "trial {trial} reversal");
    }
}
