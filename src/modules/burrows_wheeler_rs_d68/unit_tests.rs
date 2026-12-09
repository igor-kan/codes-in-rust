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
fn test_unit_burrows_wheeler_rs_d68() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{bwt_decode, bwt_encode};
    let encoded = bwt_encode(b"banana");
    assert_eq!(encoded.data, b"nnbaaa".to_vec());
    assert_eq!(encoded.primary, 3);
    assert_eq!(bwt_decode(&encoded.data, encoded.primary), b"banana".to_vec());
    let single = bwt_encode(b"x");
    assert_eq!(single.data, b"x".to_vec());
    assert_eq!(single.primary, 0);
    let repeated = bwt_encode(b"aaaa");
    assert_eq!(bwt_decode(&repeated.data, repeated.primary), b"aaaa".to_vec());
    let empty = bwt_encode(b"");
    assert!(empty.data.is_empty());
    assert_eq!(bwt_decode(&[], 0), Vec::<u8>::new());
    assert!(crate::invariants::ensure(true).is_ok());
}
