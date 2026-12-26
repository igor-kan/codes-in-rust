//! Natural cubic spline interpolation over strictly increasing knots.

/// Precomputed natural cubic spline coefficients for `n - 1` intervals.
pub struct NaturalCubicSpline {
    x: Vec<f64>,
    a: Vec<f64>,
    b: Vec<f64>,
    c: Vec<f64>,
    d: Vec<f64>,
}

impl NaturalCubicSpline {
    /// Fits a natural cubic spline (`S''(x_0) = S''(x_{n-1}) = 0`) to `(xs, ys)`.
    ///
    /// # Panics
    /// Panics if fewer than 2 points are provided, lengths differ, or `xs` is not strictly increasing.
    pub fn fit(xs: &[f64], ys: &[f64]) -> Self {
        let n = xs.len();
        assert!(n >= 2 && ys.len() == n, "need at least 2 matching points");
        for i in 0..n - 1 {
            assert!(xs[i + 1] > xs[i], "xs must be strictly increasing");
        }
        let m = n - 1;
        let h: Vec<f64> = (0..m).map(|i| xs[i + 1] - xs[i]).collect();

        let mut alpha = vec![0.0; n];
        for i in 1..m {
            alpha[i] = 3.0 * (ys[i + 1] - ys[i]) / h[i] - 3.0 * (ys[i] - ys[i - 1]) / h[i - 1];
        }

        let mut l = vec![1.0; n];
        let mut mu = vec![0.0; n];
        let mut z = vec![0.0; n];
        for i in 1..m {
            l[i] = 2.0 * (xs[i + 1] - xs[i - 1]) - h[i - 1] * mu[i - 1];
            mu[i] = h[i] / l[i];
            z[i] = (alpha[i] - h[i - 1] * z[i - 1]) / l[i];
        }

        let mut c = vec![0.0; n];
        let mut b = vec![0.0; m];
        let mut d = vec![0.0; m];
        for j in (0..m).rev() {
            c[j] = z[j] - mu[j] * c[j + 1];
            b[j] = (ys[j + 1] - ys[j]) / h[j] - h[j] * (c[j + 1] + 2.0 * c[j]) / 3.0;
            d[j] = (c[j + 1] - c[j]) / (3.0 * h[j]);
        }

        Self {
            x: xs.to_vec(),
            a: ys.to_vec(),
            b,
            c,
            d,
        }
    }

    /// Evaluates the spline at `x_val`.
    pub fn eval(&self, x_val: f64) -> f64 {
        let m = self.b.len();
        let idx = if x_val <= self.x[0] {
            0
        } else if x_val >= self.x[m] {
            m - 1
        } else {
            let pos = self.x.partition_point(|&xi| xi <= x_val);
            (pos.saturating_sub(1)).min(m - 1)
        };
        let dx = x_val - self.x[idx];
        self.a[idx] + dx * (self.b[idx] + dx * (self.c[idx] + dx * self.d[idx]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_through_all_knots_and_is_smooth() {
        let xs = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
        let ys: Vec<f64> = xs.iter().map(|&x| x.sin()).collect();
        let spline = NaturalCubicSpline::fit(&xs, &ys);
        for (&x, &y) in xs.iter().zip(ys.iter()) {
            assert!((spline.eval(x) - y).abs() < 1e-12);
        }
        assert!((spline.eval(1.5) - 1.5_f64.sin()).abs() < 0.02);
    }

    #[test]
    fn linear_data_stays_exact() {
        let xs = [0.0, 2.0, 5.0];
        let ys = [1.0, 5.0, 11.0];
        let spline = NaturalCubicSpline::fit(&xs, &ys);
        assert!((spline.eval(3.5) - 8.0).abs() < 1e-12);
    }
}
