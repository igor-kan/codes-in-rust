//! Composite trapezoidal rule for numerical definite integration.

/// Approximates `∫_a^b f(x) dx` using `n` uniform subintervals.
///
/// # Panics
/// Panics if `n == 0`.
pub fn trapezoidal<F: Fn(f64) -> f64>(f: F, a: f64, b: f64, n: usize) -> f64 {
    assert!(n > 0, "number of subintervals must be positive");
    let h = (b - a) / n as f64;
    let mut sum = 0.5 * (f(a) + f(b));
    for i in 1..n {
        sum += f(a + i as f64 * h);
    }
    sum * h
}

/// Adaptively refines the composite trapezoidal rule by doubling `n`
/// until successive estimates differ by less than `tol` or `max_steps` is reached.
pub fn adaptive_trapezoidal<F: Fn(f64) -> f64>(
    f: F,
    a: f64,
    b: f64,
    tol: f64,
    max_steps: usize,
) -> f64 {
    let mut n = 1usize;
    let mut prev = 0.5 * (b - a) * (f(a) + f(b));
    for _ in 0..max_steps {
        let h = (b - a) / (2 * n) as f64;
        let mut mid_sum = 0.0;
        for i in 0..n {
            mid_sum += f(a + (2 * i + 1) as f64 * h);
        }
        let curr = 0.5 * prev + h * mid_sum;
        if (curr - prev).abs() < tol {
            return curr;
        }
        prev = curr;
        n *= 2;
    }
    prev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrates_sin_zero_to_pi() {
        let approx = trapezoidal(|x| x.sin(), 0.0, std::f64::consts::PI, 1000);
        assert!((approx - 2.0).abs() < 1e-5);
    }

    #[test]
    fn adaptive_integrates_exp() {
        let exact = std::f64::consts::E - 1.0;
        let approx = adaptive_trapezoidal(|x| x.exp(), 0.0, 1.0, 1e-10, 18);
        assert!((approx - exact).abs() < 1e-9);
    }
}
