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
fn test_prop_gray_code_rs_d69() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{build_gray_sequence, gray_decode, gray_encode};
    let mut seed: u64 = 690600;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let value = seed ^ (seed >> 17);
        assert_eq!(gray_decode(gray_encode(value)), value, "trial {trial} round trip");
    }
    for bits in 0..=12usize {
        let sequence = build_gray_sequence(bits);
        assert_eq!(sequence.bits, bits);
        assert_eq!(sequence.codes.len(), 1usize << bits, "bits {bits} length");
        assert_eq!(sequence.codes[0], 0, "bits {bits} first code");
        let mut seen = vec![false; 1usize << bits];
        for (index, &code) in sequence.codes.iter().enumerate() {
            let slot = code as usize;
            assert!(slot < (1usize << bits), "bits {bits} range");
            assert!(!seen[slot], "bits {bits} duplicate");
            seen[slot] = true;
            if index > 0 {
                assert_eq!((sequence.codes[index - 1] ^ code).count_ones(), 1, "bits {bits} transition");
            }
        }
    }
}
