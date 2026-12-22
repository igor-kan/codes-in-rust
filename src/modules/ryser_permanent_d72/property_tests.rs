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
fn test_prop_ryser_permanent_d72() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::permanent;
    let brute = |mat: &[Vec<i64>]| -> i128 {
        let n = mat.len();
        fn rec(row: usize, mat: &[Vec<i64>], used: &mut [bool], acc: i128) -> i128 {
            if row == mat.len() {
                return acc;
            }
            let mut total = 0i128;
            for col in 0..mat.len() {
                if !used[col] {
                    used[col] = true;
                    total += rec(row + 1, mat, used, acc * mat[row][col] as i128);
                    used[col] = false;
                }
            }
            total
        }
        let mut used = vec![false; n];
        rec(0, mat, &mut used, 1)
    };
    let mut seed: u64 = 720300;
    for trial in 0..150 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 7) as usize;
        let mut mat = vec![vec![0i64; n]; n];
        for row in mat.iter_mut() {
            for cell in row.iter_mut() {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                *cell = (seed % 7) as i64 - 3;
            }
        }
        let got = permanent(&mat);
        let want = brute(&mat);
        assert_eq!(got.value, want, "trial {trial} permanent mismatch");
        let again = permanent(&mat);
        assert_eq!(again, got, "trial {trial} deterministic");
        if n > 0 && mat[0].iter().all(|&v| v == 0) {
            assert_eq!(got.value, 0, "trial {trial} zero row");
        }
    }
    for n in 1..=6usize {
        let mut eye = vec![vec![0i64; n]; n];
        for i in 0..n {
            eye[i][i] = 1;
        }
        assert_eq!(permanent(&eye).value, 1, "identity size {n}");
        let ones = vec![vec![1i64; n]; n];
        let mut fact = 1i128;
        for v in 2..=(n as i128) {
            fact *= v;
        }
        assert_eq!(permanent(&ones).value, fact, "ones factorial size {n}");
    }
}
