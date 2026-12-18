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
fn test_prop_distinct_subsequences_dp_d71() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::count_distinct_subsequences;
    use std::collections::HashSet;
    let brute = |text: &str| -> i64 {
        let bytes = text.as_bytes();
        let n = bytes.len();
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        for mask in 0..(1usize << n) {
            let mut sub = Vec::new();
            for i in 0..n {
                if (mask >> i) & 1 == 1 {
                    sub.push(bytes[i]);
                }
            }
            seen.insert(sub);
        }
        seen.len() as i64
    };
    let mut seed: u64 = 710100;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 11) as usize;
        let mut raw = vec![0u8; n];
        for slot in raw.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = b'a' + ((seed % 4) as u8);
        }
        let text = String::from_utf8(raw).unwrap();
        let got = count_distinct_subsequences(&text);
        let want = brute(&text);
        assert_eq!(got.count, want, "trial {trial} count");
        assert!(!got.sealed, "trial {trial} saturated");
        if n == 0 {
            assert_eq!(got.count, 1, "trial {trial} empty count");
        } else {
            assert!(got.count >= 2, "trial {trial} non-positive growth");
        }
    }
    for n in 1..=20usize {
        let text = "x".repeat(n);
        assert_eq!(count_distinct_subsequences(&text).count, (n + 1) as i64);
    }
}
