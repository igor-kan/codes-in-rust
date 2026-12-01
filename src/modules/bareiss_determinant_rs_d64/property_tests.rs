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
fn test_prop_bareiss_determinant_rs_d64() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    fn expand(matrix: &[Vec<i64>]) -> i128 {
        let n = matrix.len();
        if n == 0 {
            return 1;
        }
        if n == 1 {
            return matrix[0][0] as i128;
        }
        let mut total = 0i128;
        for col in 0..n {
            let mut minor = Vec::with_capacity(n - 1);
            for r in 1..n {
                let mut row = Vec::with_capacity(n - 1);
                for c in 0..n {
                    if c != col {
                        row.push(matrix[r][c]);
                    }
                }
                minor.push(row);
            }
            let term = matrix[0][col] as i128 * expand(&minor);
            if col % 2 == 0 {
                total += term;
            } else {
                total -= term;
            }
        }
        total
    }
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    for _ in 0..12 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 1 + (seed as usize % 5);
        let mut matrix = Vec::with_capacity(n);
        for _ in 0..n {
            let mut row = Vec::with_capacity(n);
            for _ in 0..n {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                row.push((seed % 11) as i64 - 5);
            }
            matrix.push(row);
        }
        let got = crate::core::determinant(&matrix).unwrap();
        assert_eq!(got, expand(&matrix));
        let mut transposed = vec![vec![0i64; n]; n];
        for i in 0..n {
            for j in 0..n {
                transposed[j][i] = matrix[i][j];
            }
        }
        assert_eq!(crate::core::determinant(&transposed).unwrap(), got);
    }
}
