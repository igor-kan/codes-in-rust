//! Romberg numerical integration using Richardson extrapolation.

/// Approximates `∫_a^b f(x) dx` using a Romberg table of order up to `max_order`.
pub fn romberg<F: Fn(f64) -> f64>(
    f: F,
    a: f64,
    b: f64,
    tol: f64,
    max_order: usize,
) -> f64 {
    assert!(max_order > 0, "max_order must be positive");
    let mut r = vec![vec![0.0; max_order]; max_order];
    let mut h = b - a;
    r[0][0] = 0.5 * h * (f(a) + f(b));

    for i in 1..max_order {
        h *= 0.5;
        let steps = 1usize << (i - 1);
        let mut sum = 0.0;
        for k in 0..steps {
            sum += f(a + (2 * k + 1) as f64 * h);
        }
        r[i][0] = 0.5 * r[i - 1][0] + h * sum;

        let mut pow4 = 1.0;
        for j in 1..=i {
            pow4 *= 4.0;
            r[i][j] = r[i][j - 1] + (r[i][j - 1] - r[i - 1][j - 1]) / (pow4 - 1.0);
        }

        if (r[i][i] - r[i - 1][i - 1]).abs() < tol {
            return r[i][i];
        }
    }
    r[max_order - 1][max_order - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_accuracy_on_smooth_integrals() {
        let exact = std::f64::consts::FRAC_PI_4;
        let approx = romberg(|x| 1.0 / (1.0 + x * x), 0.0, 1.0, 1e-12, 10);
        assert!((approx - exact).abs() < 1e-11);
    }

    #[test]
    fn exact_on_quartic_polynomial() {
        let exact = 1.0 / 5.0;
        let approx = romberg(|x| x.powi(4), 0.0, 1.0, 1e-14, 6);
        assert!((approx - exact).abs() < 1e-13);
    }
}
