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
fn test_unit_reed_solomon_erasures_rs_d66() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{rs_decode, rs_encode};
    use crate::types::RsLayout;
    let layout = RsLayout { n: 6, k: 4 };
    let message = [5u8, 17, 33, 200];
    let code = rs_encode(layout, &message);
    assert_eq!(code.len(), 6);
    for i in 0..4 {
        assert_eq!(code[i], message[i], "systematic prefix {i}");
    }
    let erased = [false, true, false, false, false, false];
    let recovered = rs_decode(layout, &code, &erased).expect("decode with one erasure");
    assert_eq!(recovered, code);
    let mut tampered = code.clone();
    tampered[5] ^= 0x7f;
    assert!(rs_decode(layout, &tampered, &erased).is_none());
    let too_many = [true, true, true, false, false, false];
    assert!(rs_decode(layout, &code, &too_many).is_none());
    assert!(rs_decode(RsLayout { n: 4, k: 5 }, &code, &[]).is_none());
    assert!(rs_encode(RsLayout { n: 0, k: 0 }, &message).is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
