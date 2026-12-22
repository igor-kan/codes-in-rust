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
fn test_prop_sorted_matrix_kth_d72() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::kth_smallest_in_sorted_matrix;
    let mut seed: u64 = 720600;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let rows = 1 + (seed % 6) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cols = 1 + (seed % 6) as usize;
        let mut matrix = vec![vec![0i64; cols]; rows];
        for r in 0..rows {
            for c in 0..cols {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let up = if r > 0 { matrix[r - 1][c] } else { -20 };
                let left = if c > 0 { matrix[r][c - 1] } else { -20 };
                let base = up.max(left);
                matrix[r][c] = base + (seed % 4) as i64;
            }
        }
        let mut flat: Vec<i64> = matrix.iter().flatten().copied().collect();
        flat.sort_unstable();
        for k in 1..=flat.len() {
            let got = kth_smallest_in_sorted_matrix(&matrix, k).expect("valid query");
            assert_eq!(got.value, flat[k - 1], "trial {trial} k {k}");
            assert!(
                got.probes <= 64 * (rows + cols + 1),
                "trial {trial} probe bound"
            );
        }
        assert!(kth_smallest_in_sorted_matrix(&matrix, flat.len() + 1).is_none());
        assert!(kth_smallest_in_sorted_matrix(&matrix, 0).is_none());
    }
}
