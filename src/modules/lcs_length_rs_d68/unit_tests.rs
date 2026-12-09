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
fn test_unit_lcs_length_rs_d68() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::longest_common_subsequence;
    let simple = longest_common_subsequence(b"ABC", b"AC");
    assert_eq!(simple.length, 2);
    assert_eq!(simple.sequence, vec![b'A', b'C']);
    let classic = longest_common_subsequence(b"AGGTAB", b"GXTXAYB");
    assert_eq!(classic.length, 4);
    assert_eq!(classic.sequence.len(), classic.length);
    let none = longest_common_subsequence(b"ABC", b"XYZ");
    assert_eq!(none.length, 0);
    assert!(none.sequence.is_empty());
    let empty_left = longest_common_subsequence(b"", b"ABC");
    assert_eq!(empty_left.length, 0);
    let empty_both = longest_common_subsequence(b"", b"");
    assert_eq!(empty_both.length, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
