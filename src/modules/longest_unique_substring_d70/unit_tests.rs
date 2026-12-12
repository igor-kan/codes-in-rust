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
fn test_unit_longest_unique_substring_d70() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::longest_unique_substring;
    assert_eq!(longest_unique_substring("abcabcbb"), 3);
    assert_eq!(longest_unique_substring("bbbbb"), 1);
    assert_eq!(longest_unique_substring("pwwkew"), 3);
    assert_eq!(longest_unique_substring(""), 0);
    assert_eq!(longest_unique_substring("abcdef"), 6);
    assert_eq!(longest_unique_substring("abba"), 2);
    assert_eq!(longest_unique_substring("tmmzuxt"), 5);
    assert_eq!(longest_unique_substring("dvdf"), 3);
    assert!(crate::invariants::ensure(true).is_ok());
}
