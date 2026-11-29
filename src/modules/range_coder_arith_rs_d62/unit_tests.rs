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
fn test_unit_range_coder_arith_rs_d62() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let cases: [&[u8]; 4] = [
        b"",
        b"a",
        b"hello hello hello",
        &[0u8, 255, 1, 254, 128, 0, 7],
    ];
    for input in cases {
        let encoded = crate::core::encode_range(input);
        assert_eq!(crate::core::decode_range(&encoded), input);
    }
    let long: Vec<u8> = (0..400usize).map(|i| ((i * 37 + 11) % 256) as u8).collect();
    let encoded = crate::core::encode_range(&long);
    assert_eq!(crate::core::decode_range(&encoded), long);
    assert_eq!(crate::core::stats(&long, &encoded).input_bytes, 400);
    let repeated = vec![b'a'; 1000];
    let compressed = crate::core::encode_range(&repeated);
    assert!(compressed.len() < repeated.len(), "skewed stream did not compress");
    assert_eq!(crate::core::decode_range(&compressed), repeated);
    assert!(!crate::core::encode_range(b"aaaa").is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
