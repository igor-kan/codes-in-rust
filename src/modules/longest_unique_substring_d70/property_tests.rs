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
fn test_prop_longest_unique_substring_d70() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::longest_unique_substring;
    fn brute(text: &str) -> usize {
        let bytes = text.as_bytes();
        let mut best = 0usize;
        for i in 0..bytes.len() {
            let mut seen = [false; 256];
            for j in i..bytes.len() {
                let c = bytes[j] as usize;
                if seen[c] {
                    break;
                }
                seen[c] = true;
                best = best.max(j - i + 1);
            }
        }
        best
    }
    let mut seed: u64 = 700100;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 12) as usize;
        let mut raw = vec![0u8; n];
        for slot in raw.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = b'a' + ((seed % 4) as u8);
        }
        let text = String::from_utf8(raw).unwrap();
        let got = longest_unique_substring(&text);
        assert_eq!(got, brute(&text), "trial {trial} length");
        assert!(got <= n, "trial {trial} length bound");
        if n > 0 {
            assert!(got >= 1, "trial {trial} non-positive length");
        }
    }
}
