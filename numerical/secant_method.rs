//! Secant method for scalar root finding without analytical derivatives.

/// Finds a root of `f` starting from initial guesses `x0` and `x1`.
///
/// Returns `Some(root)` if `|f(x)| < tol` or `|x_{k+1} - x_k| < tol` within
/// `max_iter` iterations, or `None` if the method stalls or fails to converge.
pub fn secant_method<F: Fn(f64) -> f64>(
    f: F,
    mut x0: f64,
    mut x1: f64,
    tol: f64,
    max_iter: usize,
) -> Option<f64> {
    let mut f0 = f(x0);
    let mut f1 = f(x1);
    for _ in 0..max_iter {
        if f1.abs() < tol {
            return Some(x1);
        }
        let denom = f1 - f0;
        if denom.abs() < 1e-15 {
            return None;
        }
        let x2 = x1 - f1 * (x1 - x0) / denom;
        if (x2 - x1).abs() < tol {
            return Some(x2);
        }
        x0 = x1;
        f0 = f1;
        x1 = x2;
        f1 = f(x1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_sqrt_two() {
        let root = secant_method(|x| x * x - 2.0, 1.0, 2.0, 1e-12, 50).unwrap();
        assert!((root - std::f64::consts::SQRT_2).abs() < 1e-11);
    }

    #[test]
    fn finds_cos_fixed_point() {
        let root = secant_method(|x| x.cos() - x, 0.0, 1.0, 1e-12, 50).unwrap();
        assert!((root.cos() - root).abs() < 1e-11);
    }
}
