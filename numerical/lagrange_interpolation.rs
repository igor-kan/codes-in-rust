//! Lagrange polynomial interpolation and barycentric evaluation.

/// Evaluates the unique polynomial interpolating `(xs[i], ys[i])` at `x`.
///
/// # Panics
/// Panics if `xs` is empty or `xs.len() != ys.len()`.
pub fn lagrange_eval(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    assert!(!xs.is_empty() && xs.len() == ys.len(), "invalid nodes");
    let n = xs.len();
    let mut total = 0.0;
    for i in 0..n {
        let mut basis = 1.0;
        for j in 0..n {
            if i != j {
                basis *= (x - xs[j]) / (xs[i] - xs[j]);
            }
        }
        total += ys[i] * basis;
    }
    total
}

/// Computes barycentric weights `w_i = 1 / ∏_{j != i} (x_i - x_j)`.
pub fn barycentric_weights(xs: &[f64]) -> Vec<f64> {
    let n = xs.len();
    let mut w = vec![1.0; n];
    for i in 0..n {
        let mut prod = 1.0;
        for j in 0..n {
            if i != j {
                prod *= xs[i] - xs[j];
            }
        }
        w[i] = 1.0 / prod;
    }
    w
}

/// Evaluates the interpolating polynomial using precomputed barycentric weights.
pub fn barycentric_eval(xs: &[f64], ys: &[f64], weights: &[f64], x: f64) -> f64 {
    let mut num = 0.0;
    let mut den = 0.0;
    for i in 0..xs.len() {
        let diff = x - xs[i];
        if diff == 0.0 {
            return ys[i];
        }
        let term = weights[i] / diff;
        num += term * ys[i];
        den += term;
    }
    num / den
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reproduces_quadratic_exactly() {
        let xs = [-1.0, 0.0, 2.0];
        let f = |x: f64| 3.0 * x * x - 2.0 * x + 5.0;
        let ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();
        let w = barycentric_weights(&xs);
        for probe in [-2.0, 0.5, 1.0, 1.5, 3.0] {
            let expected = f(probe);
            assert!((lagrange_eval(&xs, &ys, probe) - expected).abs() < 1e-12);
            assert!((barycentric_eval(&xs, &ys, &w, probe) - expected).abs() < 1e-12);
        }
    }
}
