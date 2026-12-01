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
fn test_unit_leb128_varint_rs_d64() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::encode_u64(0), vec![0x00]);
    assert_eq!(crate::core::encode_u64(1), vec![0x01]);
    assert_eq!(crate::core::encode_u64(127), vec![0x7F]);
    assert_eq!(crate::core::encode_u64(128), vec![0x80, 0x01]);
    assert_eq!(crate::core::encode_u64(300), vec![0xAC, 0x02]);
    assert_eq!(crate::core::encode_u64(624485), vec![0xE5, 0x8E, 0x26]);
    let max = crate::core::encode_u64(u64::MAX);
    assert_eq!(max.len(), 10);
    assert_eq!(crate::core::decode_u64(&max).unwrap().value, u64::MAX);
    let signed = crate::core::encode_i64(-3);
    let back = crate::core::decode_i64(&signed).unwrap();
    assert_eq!(back.value as i64, -3);
    assert_eq!(back.consumed, signed.len());
    assert!(crate::core::decode_u64(&[]).is_err());
    assert!(crate::core::decode_u64(&[0x80]).is_err());
    assert!(crate::core::decode_u64(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x02]).is_err());
    assert!(crate::invariants::ensure(true).is_ok());
}
