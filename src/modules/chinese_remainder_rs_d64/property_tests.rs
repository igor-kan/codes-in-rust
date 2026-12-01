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
fn test_prop_chinese_remainder_rs_d64() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let primes = [3i128, 5, 7, 11, 13, 17];
    let mut seed: u64 = 0xfeed_face_dead_beef;
    for trial in 0..20 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let count = 1 + (seed as usize % primes.len());
        let mut residues = Vec::with_capacity(count);
        let mut moduli = Vec::with_capacity(count);
        let mut product = 1i128;
        for index in 0..count {
            moduli.push(primes[index]);
            product *= primes[index];
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            residues.push((seed % 1000) as i128);
        }
        let solution = crate::core::combine(&residues, &moduli).unwrap();
        assert_eq!(solution.modulus, product);
        assert!(solution.residue >= 0 && solution.residue < product);
        for index in 0..count {
            assert_eq!(solution.residue % moduli[index], residues[index] % moduli[index]);
        }
        let mut brute = -1i128;
        for candidate in 0..product {
            if moduli.iter().enumerate().all(|(index, &m)| candidate % m == residues[index] % m) {
                brute = candidate;
                break;
            }
        }
        assert_eq!(brute, solution.residue);
        assert!(trial < 20);
    }
}
