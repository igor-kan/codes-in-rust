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
fn test_prop_binary_gcd_rs_d67() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::binary_gcd;
    let euclid = |a: i64, b: i64| -> i64 {
        let mut x = a.abs();
        let mut y = b.abs();
        while y != 0 {
            let t = x % y;
            x = y;
            y = t;
        }
        x
    };
    let mut seed: u64 = 314159;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let a = (seed % 1_000_000) as i64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let b = (seed % 1_000_000) as i64;
        let got = binary_gcd(a, b);
        let want = euclid(a, b);
        assert_eq!(got, want, "trial {trial} gcd({a},{b})");
        if got != 0 {
            assert_eq!(a % got, 0, "trial {trial} divisibility of a");
            assert_eq!(b % got, 0, "trial {trial} divisibility of b");
        }
    }
    assert_eq!(binary_gcd(123456789, 987654321), euclid(123456789, 987654321));
}
