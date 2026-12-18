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
fn test_unit_distinct_subsequences_dp_d71() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::count_distinct_subsequences;
    let cases: [(&str, i64); 10] = [
        ("", 1),
        ("a", 2),
        ("aa", 3),
        ("ab", 4),
        ("aba", 7),
        ("abc", 8),
        ("aaa", 4),
        ("abab", 12),
        ("banana", 40),
        ("abcabc", 52),
    ];
    for (text, want) in cases {
        let got = count_distinct_subsequences(text);
        assert_eq!(got.count, want, "count({text})");
        assert!(!got.sealed, "unexpected saturation for {text}");
        if text.is_empty() {
            assert_eq!(got.count, 1, "empty string must have one subsequence");
        } else {
            assert!(got.count >= 2, "non-empty string must have two subsequences");
        }
    }
    assert!(crate::invariants::ensure(true).is_ok());
}
