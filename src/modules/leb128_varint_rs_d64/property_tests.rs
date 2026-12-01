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
fn test_prop_leb128_varint_rs_d64() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed: u64 = 0xdead_beef_cafe_babe;
    for _ in 0..40 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let value = seed;
        let encoded = crate::core::encode_u64(value);
        assert!(encoded.len() <= 10);
        let decoded = crate::core::decode_u64(&encoded).unwrap();
        assert_eq!(decoded.value, value);
        assert_eq!(decoded.consumed, encoded.len());
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let signed = seed as i64;
        let signed_bytes = crate::core::encode_i64(signed);
        let signed_back = crate::core::decode_i64(&signed_bytes).unwrap();
        assert_eq!(signed_back.value as i64, signed);
        assert_eq!(signed_back.consumed, signed_bytes.len());
    }
    assert_eq!(crate::core::encode_i64(i64::MIN).len(), 10);
    let extremes = crate::core::decode_i64(&crate::core::encode_i64(i64::MIN)).unwrap();
    assert_eq!(extremes.value as i64, i64::MIN);
}
