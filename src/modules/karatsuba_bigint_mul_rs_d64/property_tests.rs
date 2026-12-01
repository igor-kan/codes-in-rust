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
fn test_prop_karatsuba_bigint_mul_rs_d64() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed: u64 = 0x0123_4567_89ab_cdef;
    for _ in 0..18 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let left_len = 1 + (seed as usize % 90);
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let right_len = 1 + (seed as usize % 90);
        let mut left = Vec::with_capacity(left_len);
        let mut right = Vec::with_capacity(right_len);
        for _ in 0..left_len {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            left.push((seed % 1_000_000_000) as u32);
        }
        for _ in 0..right_len {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            right.push((seed % 1_000_000_000) as u32);
        }
        let fast = crate::core::karatsuba(&left, &right);
        let slow = crate::core::schoolbook(&left, &right);
        assert_eq!(fast, slow);
        assert_eq!(crate::core::karatsuba(&right, &left), slow);
    }
    for _ in 0..10 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let len = 1 + (seed as usize % 70);
        let mut text = String::new();
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        text.push((b'1' + (seed % 9) as u8) as char);
        for _ in 1..len {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            text.push((b'0' + (seed % 10) as u8) as char);
        }
        let parsed = crate::core::from_decimal(&text).unwrap();
        assert_eq!(crate::core::to_decimal(&parsed), text);
    }
}
