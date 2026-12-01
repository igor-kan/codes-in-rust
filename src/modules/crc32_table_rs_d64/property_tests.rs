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
fn test_prop_crc32_table_rs_d64() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..20 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let length = (seed as usize) % 96;
        let mut data = Vec::with_capacity(length);
        for _ in 0..length {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            data.push((seed >> 24) as u8);
        }
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let split = if data.is_empty() { 0 } else { (seed as usize) % data.len() };
        let (left, right) = data.split_at(split);
        let one_shot = crate::core::crc32(&data);
        let continued = crate::core::crc32_update(crate::core::crc32(left), right);
        assert_eq!(one_shot, continued);
        assert_eq!(crate::core::digest(&data).length, data.len());
        assert_eq!(crate::core::crc32(&data), crate::core::crc32(&data));
    }
}
