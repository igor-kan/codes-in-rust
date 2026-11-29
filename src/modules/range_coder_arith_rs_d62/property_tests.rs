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
fn test_prop_range_coder_arith_rs_d62() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed = 0xcafebabedeadbeefu64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed
    };
    for _ in 0..60 {
        let length = (next() % 48) as usize;
        let payload: Vec<u8> = (0..length).map(|_| (next() % 256) as u8).collect();
        let encoded = crate::core::encode_range(&payload);
        assert!(!encoded.is_empty());
        assert_eq!(crate::core::decode_range(&encoded), payload);
    }
    let skewed: Vec<u8> = (0..200usize).map(|i| (i % 3) as u8).collect();
    assert!(crate::core::encode_range(&skewed).len() < skewed.len());
    assert!(crate::core::stats(&skewed, &crate::core::encode_range(&skewed)).output_bytes > 0);
}
