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
fn test_prop_manacher_rs_d1223() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let s = b"abacdfgdcabaabac";
    let (st, ln) = crate::core::longest_palindrome(s);
    let sub = &s[st..st + ln];
    let rev: Vec<u8> = sub.iter().copied().rev().collect();
    assert_eq!(sub, rev.as_slice());
}
