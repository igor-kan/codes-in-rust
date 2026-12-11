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
fn test_unit_gray_code_rs_d69() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{build_gray_sequence, gray_decode, gray_encode};
    let sequence = build_gray_sequence(3);
    assert_eq!(sequence.bits, 3);
    assert_eq!(sequence.codes, vec![0, 1, 3, 2, 6, 7, 5, 4]);
    for value in 0u64..64 {
        assert_eq!(gray_decode(gray_encode(value)), value);
    }
    assert_eq!(gray_encode(0), 0);
    assert_eq!(gray_decode(0), 0);
    assert_eq!(gray_encode(5), 7);
    assert_eq!(gray_decode(7), 5);
    let zero = build_gray_sequence(0);
    assert_eq!(zero.codes, vec![0]);
    let too_wide = build_gray_sequence(21);
    assert!(too_wide.codes.is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
