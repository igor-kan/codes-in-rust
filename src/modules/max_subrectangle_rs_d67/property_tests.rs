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
fn test_prop_max_subrectangle_rs_d67() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::max_sum_subrectangle;
    let brute = |matrix: &[Vec<i64>]| -> i64 {
        if matrix.is_empty() || matrix[0].is_empty() {
            return 0;
        }
        let rows = matrix.len();
        let cols = matrix[0].len();
        let mut best = i64::MIN / 4;
        for top in 0..rows {
            for bottom in top..rows {
                for left in 0..cols {
                    for right in left..cols {
                        let mut total = 0i64;
                        for r in top..=bottom {
                            for c in left..=right {
                                total += matrix[r][c];
                            }
                        }
                        if total > best {
                            best = total;
                        }
                    }
                }
            }
        }
        best
    };
    let mut seed: u64 = 555111;
    for trial in 0..120 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let rows = 1 + (seed % 4) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cols = 1 + (seed % 4) as usize;
        let mut matrix = vec![vec![0i64; cols]; rows];
        for r in 0..rows {
            for c in 0..cols {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                matrix[r][c] = (seed % 19) as i64 - 9;
            }
        }
        let best = max_sum_subrectangle(&matrix);
        let want = brute(&matrix);
        assert_eq!(best.sum, want, "trial {trial}");
        assert!(best.top <= best.bottom && best.left <= best.right, "trial {trial} bounds");
        let mut total = 0i64;
        for r in best.top..=best.bottom {
            for c in best.left..=best.right {
                total += matrix[r][c];
            }
        }
        assert_eq!(total, best.sum, "trial {trial} report");
    }
}
