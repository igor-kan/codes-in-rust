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
fn test_prop_burrows_wheeler_rs_d68() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{bwt_decode, bwt_encode};
    let mut seed: u64 = 1357911;
    for trial in 0..120 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 41) as usize;
        let mut input = vec![0u8; n];
        for slot in input.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = b'a' + (seed % 4) as u8;
        }
        let encoded = bwt_encode(&input);
        assert_eq!(encoded.data.len(), input.len(), "trial {trial} length");
        if n > 0 {
            assert!(encoded.primary < n, "trial {trial} primary bound");
        }
        let decoded = bwt_decode(&encoded.data, encoded.primary);
        assert_eq!(decoded, input, "trial {trial} roundtrip");
        let again = bwt_encode(&decoded);
        assert_eq!(again.data, encoded.data, "trial {trial} stable encode");
        assert_eq!(again.primary, encoded.primary, "trial {trial} stable primary");
    }
}
