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
fn test_prop_reed_solomon_erasures_rs_d66() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{rs_decode, rs_encode};
    use crate::types::RsLayout;
    let mut seed: u64 = 20241234;
    for trial in 0..40 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let k = 1 + (seed % 6) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (k + (seed % 5) as usize).min(10);
        let layout = RsLayout { n, k };
        let mut message = vec![0u8; k];
        for value in message.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *value = (seed >> 33) as u8;
        }
        let code = rs_encode(layout, &message);
        assert_eq!(code.len(), n, "trial {trial}");
        let erasable = n - k;
        let mut erased = vec![false; n];
        let mut count = 0usize;
        for i in 0..n {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            if count < erasable && seed % 3 == 0 {
                erased[i] = true;
                count += 1;
            }
        }
        let recovered = rs_decode(layout, &code, &erased)
            .unwrap_or_else(|| panic!("trial {trial} failed with {count} erasures"));
        assert_eq!(recovered, code, "trial {trial}");
        let mut over = vec![false; n];
        let mut extra = n - k + 1;
        for flag in over.iter_mut() {
            if extra == 0 {
                break;
            }
            *flag = true;
            extra -= 1;
        }
        assert!(rs_decode(layout, &code, &over).is_none(), "trial {trial}");
    }
}
