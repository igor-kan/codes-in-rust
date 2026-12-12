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
fn test_prop_maximal_square_dp_d70() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::maximal_square;
    fn brute(matrix: &[Vec<i32>]) -> usize {
        let rows = matrix.len();
        if rows == 0 {
            return 0;
        }
        let cols = matrix[0].len();
        let mut best = 0usize;
        for r in 0..rows {
            for c in 0..cols {
                let mut k = 1usize;
                while r + k <= rows && c + k <= cols {
                    let mut ok = true;
                    for i in r..r + k {
                        for j in c..c + k {
                            if matrix[i][j] != 1 {
                                ok = false;
                                break;
                            }
                        }
                        if !ok {
                            break;
                        }
                    }
                    if !ok {
                        break;
                    }
                    best = best.max(k);
                    k += 1;
                }
            }
        }
        best
    }
    let mut seed: u64 = 700200;
    for trial in 0..150 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let rows = (seed % 6) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cols = (seed % 6) as usize;
        let mut matrix = vec![vec![0i32; cols]; rows];
        for r in 0..rows {
            for c in 0..cols {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                matrix[r][c] = (seed % 2) as i32;
            }
        }
        let got = maximal_square(&matrix);
        let want = brute(&matrix);
        assert_eq!(got.side, want, "trial {trial} side");
        assert_eq!(got.area, want * want, "trial {trial} area");
        assert!(got.side <= rows.min(cols), "trial {trial} dimension bound");
    }
}
