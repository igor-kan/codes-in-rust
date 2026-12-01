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
fn test_unit_crc32_table_rs_d64() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    assert_eq!(crate::core::crc32(b""), 0);
    assert_eq!(crate::core::crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crate::core::crc32(b"The quick brown fox jumps over the lazy dog"), 0x414F_A339);
    let split = crate::core::crc32_update(crate::core::crc32(b"1234"), b"56789");
    assert_eq!(split, crate::core::crc32(b"123456789"));
    let digest = crate::core::digest(b"123456789");
    assert_eq!(digest.length, 9);
    assert_eq!(digest.value, 0xCBF4_3926);
    let table = crate::core::make_table();
    assert_eq!(crate::core::crc32_with_table(&table, b"123456789"), 0xCBF4_3926);
    assert!(crate::invariants::ensure(true).is_ok());
}
