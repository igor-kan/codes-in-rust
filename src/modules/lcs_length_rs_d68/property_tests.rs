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
fn test_prop_lcs_length_rs_d68() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::longest_common_subsequence;
    fn brute(a: &[u8], b: &[u8]) -> usize {
        if a.is_empty() || b.is_empty() {
            return 0;
        }
        if a[0] == b[0] {
            1 + brute(&a[1..], &b[1..])
        } else {
            brute(&a[1..], b).max(brute(a, &b[1..]))
        }
    }
    let is_subsequence = |sub: &[u8], full: &[u8]| -> bool {
        let mut it = full.iter();
        sub.iter().all(|c| it.any(|x| x == c))
    };
    let mut seed: u64 = 20250168;
    for trial in 0..120 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let a_len = (seed % 9) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let b_len = (seed % 9) as usize;
        let mut a = vec![0u8; a_len];
        for slot in a.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = b'a' + (seed % 3) as u8;
        }
        let mut b = vec![0u8; b_len];
        for slot in b.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = b'a' + (seed % 3) as u8;
        }
        let result = longest_common_subsequence(&a, &b);
        let want = brute(&a, &b);
        assert_eq!(result.length, want, "trial {trial}");
        assert_eq!(result.sequence.len(), result.length, "trial {trial} length");
        assert!(is_subsequence(&result.sequence, &a), "trial {trial} not in a");
        assert!(is_subsequence(&result.sequence, &b), "trial {trial} not in b");
    }
}
