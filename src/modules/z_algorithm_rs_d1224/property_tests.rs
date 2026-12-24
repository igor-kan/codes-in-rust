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
fn test_prop_z_algorithm_rs_d1224() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let s = b"aabxaabxcaabxaabxay";
    let z = crate::core::z_array(s);
    for i in 1..s.len() {
        let mut e = 0;
        while i + e < s.len() && s[e] == s[i + e] { e += 1; }
        assert_eq!(z[i], e);
    }
}
