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
fn test_prop_spiral_matrix_rs_d69() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::spiral_traverse;
    let mut seed: u64 = 690500;
    for trial in 0..150 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let rows = (seed % 6) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cols = (seed % 6) as usize;
        let mut matrix = vec![vec![0i64; cols]; rows];
        for r in 0..rows {
            for c in 0..cols {
                matrix[r][c] = (r * cols + c) as i64;
            }
        }
        let result = spiral_traverse(&matrix);
        let want_cols = if rows == 0 { 0 } else { cols };
        assert_eq!(result.rows, rows, "trial {trial} rows");
        assert_eq!(result.cols, want_cols, "trial {trial} cols");
        assert_eq!(result.order.len(), rows * cols, "trial {trial} length");
        let mut seen = vec![false; rows * cols];
        for &value in &result.order {
            let index = value as usize;
            assert!(index < rows * cols, "trial {trial} range");
            assert!(!seen[index], "trial {trial} duplicate");
            seen[index] = true;
        }
        for flag in seen {
            assert!(flag, "trial {trial} missing cell");
        }
    }
}
