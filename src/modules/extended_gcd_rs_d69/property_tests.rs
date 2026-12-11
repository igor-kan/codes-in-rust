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
fn test_prop_extended_gcd_rs_d69() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::extended_gcd;
    fn euclid(mut a: i64, mut b: i64) -> i64 {
        if a < 0 {
            a = -a;
        }
        if b < 0 {
            b = -b;
        }
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        a
    }
    let mut seed: u64 = 690300;
    for trial in 0..300 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let a = (seed % 2_000_001) as i64 - 1_000_000;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let b = (seed % 2_000_001) as i64 - 1_000_000;
        let result = extended_gcd(a, b);
        assert!(result.gcd >= 0, "trial {trial} sign");
        assert_eq!(result.gcd, euclid(a, b), "trial {trial} gcd");
        assert_eq!(a * result.x + b * result.y, result.gcd, "trial {trial} identity");
        if result.gcd != 0 {
            assert_eq!(a % result.gcd, 0, "trial {trial} divides a");
            assert_eq!(b % result.gcd, 0, "trial {trial} divides b");
        }
    }
}
