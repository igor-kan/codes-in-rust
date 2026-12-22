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
fn test_prop_pollard_pm1_factor_d72() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::pollard_pm1_factor;
    let mut seed: u64 = 720200;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 1 + (seed % 50000);
        let bound = 64u64;
        let got = pollard_pm1_factor(n, bound);
        if let Some(d) = got.factor {
            assert!(d > 1 && d < n, "trial {trial} trivial factor");
            assert_eq!(n % d, 0, "trial {trial} non-divisor");
        }
        assert!(got.steps <= bound as u32, "trial {trial} step bound");
        let again = pollard_pm1_factor(n, bound);
        assert_eq!(again, got, "trial {trial} deterministic");
        if n % 2 == 0 && n > 2 {
            assert_eq!(got.factor, Some(2), "trial {trial} even shortcut");
        }
    }
    for p in [3u64, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        let n = p * p;
        let got = pollard_pm1_factor(n, 128);
        if let Some(d) = got.factor {
            assert!(d > 1 && d < n, "square factor range");
            assert_eq!(n % d, 0, "square factor divisibility");
        }
        assert!(got.steps <= 128, "square step bound");
    }
}
