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
fn test_prop_totient_sieve_rs_d68() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::totient_sieve;
    let table = totient_sieve(300);
    let gcd = |mut a: u64, mut b: u64| -> u64 {
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a
    };
    for n in 1..=300usize {
        let mut coprime = 0u64;
        for k in 1..=n {
            if gcd(k as u64, n as u64) == 1 {
                coprime += 1;
            }
        }
        assert_eq!(table.phi[n], coprime, "n={n} coprime count");
    }
    for n in 1..=200usize {
        let mut divisor_sum = 0u64;
        for d in 1..=n {
            if n % d == 0 {
                divisor_sum += table.phi[d];
            }
        }
        assert_eq!(divisor_sum, n as u64, "n={n} divisor identity");
    }
}
