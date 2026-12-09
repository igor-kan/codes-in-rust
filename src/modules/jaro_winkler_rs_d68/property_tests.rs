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
fn test_prop_jaro_winkler_rs_d68() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::jaro_winkler;
    let mut seed: u64 = 77700168;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let a_len = (seed % 9) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let b_len = (seed % 9) as usize;
        let mut a = vec![0u8; a_len];
        for slot in a.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = b'a' + (seed % 4) as u8;
        }
        let mut b = vec![0u8; b_len];
        for slot in b.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = b'a' + (seed % 4) as u8;
        }
        let forward = jaro_winkler(&a, &b);
        let backward = jaro_winkler(&b, &a);
        assert!((forward.jaro - backward.jaro).abs() < 1e-9, "trial {trial} symmetry");
        assert!(forward.jaro >= 0.0 && forward.jaro <= 1.0, "trial {trial} jaro range");
        assert!(forward.winkler >= 0.0 && forward.winkler <= 1.0, "trial {trial} winkler range");
        assert!(forward.winkler + 1e-12 >= forward.jaro, "trial {trial} monotone");
        let same = jaro_winkler(&a, &a);
        assert!((same.jaro - 1.0).abs() < 1e-12, "trial {trial} self jaro");
        assert!((same.winkler - 1.0).abs() < 1e-12, "trial {trial} self winkler");
    }
}
