//! Modified Gram-Schmidt orthonormalization for a set of vectors.

/// Computes the Euclidean dot product of two equal-length vectors.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "dimension mismatch");
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

/// Returns an orthonormal basis spanning the linearly independent input `vectors`.
///
/// Vectors whose residual norm is below `tol` are skipped as linearly dependent.
pub fn modified_gram_schmidt(vectors: &[Vec<f64>], tol: f64) -> Vec<Vec<f64>> {
    let mut work: Vec<Vec<f64>> = vectors.to_vec();
    let mut basis = Vec::new();
    for i in 0..work.len() {
        let norm = dot(&work[i], &work[i]).sqrt();
        if norm < tol {
            continue;
        }
        let q: Vec<f64> = work[i].iter().map(|&x| x / norm).collect();
        for wj in &mut work[i + 1..] {
            let proj = dot(&q, wj);
            for (val, &qk) in wj.iter_mut().zip(q.iter()) {
                *val -= proj * qk;
            }
        }
        basis.push(q);
    }
    basis
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produces_orthonormal_basis() {
        let input = vec![
            vec![1.0, 1.0, 0.0],
            vec![1.0, 0.0, 1.0],
            vec![0.0, 1.0, 1.0],
        ];
        let q = modified_gram_schmidt(&input, 1e-12);
        assert_eq!(q.len(), 3);
        for i in 0..3 {
            for j in 0..3 {
                let expected = if i == j { 1.0 } else { 0.0 };
                assert!((dot(&q[i], &q[j]) - expected).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn drops_dependent_vector() {
        let input = vec![vec![1.0, 0.0], vec![2.0, 0.0], vec![0.0, 3.0]];
        let q = modified_gram_schmidt(&input, 1e-12);
        assert_eq!(q.len(), 2);
    }
}
