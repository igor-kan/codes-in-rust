//! Gauss-Seidel iterative solver for linear systems `Ax = b`.

/// Solves `Ax = b` using Gauss-Seidel iteration starting from `x = 0`.
///
/// Converges reliably for strictly diagonally dominant or symmetric positive-definite matrices.
pub fn gauss_seidel(a: &[Vec<f64>], b: &[f64], tol: f64, max_iter: usize) -> Option<Vec<f64>> {
    let n = b.len();
    assert_eq!(a.len(), n, "matrix row count mismatch");
    let mut x = vec![0.0; n];
    for _ in 0..max_iter {
        let mut max_diff = 0.0_f64;
        for i in 0..n {
            let diag = a[i][i];
            if diag.abs() < 1e-15 {
                return None;
            }
            let mut sum = b[i];
            for j in 0..n {
                if j != i {
                    sum -= a[i][j] * x[j];
                }
            }
            let next = sum / diag;
            max_diff = max_diff.max((next - x[i]).abs());
            x[i] = next;
        }
        if max_diff < tol {
            return Some(x);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_diagonally_dominant_system() {
        let a = vec![
            vec![10.0, -1.0, 2.0, 0.0],
            vec![-1.0, 11.0, -1.0, 3.0],
            vec![2.0, -1.0, 10.0, -1.0],
            vec![0.0, 3.0, -1.0, 8.0],
        ];
        let b = vec![6.0, 25.0, -11.0, 15.0];
        let x = gauss_seidel(&a, &b, 1e-12, 100).unwrap();
        let expected = [1.0, 2.0, -1.0, 1.0];
        for (xi, ei) in x.iter().zip(expected.iter()) {
            assert!((xi - ei).abs() < 1e-10);
        }
    }
}
