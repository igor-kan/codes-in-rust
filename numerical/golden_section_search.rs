//! Golden-section search for derivative-free minimization of a unimodal 1D function.

/// Minimizes `f` on `[a, b]` using golden-section search until bracket width `<= tol`.
pub fn golden_section_min<F: Fn(f64) -> f64>(
    f: F,
    mut a: f64,
    mut b: f64,
    tol: f64,
) -> (f64, f64) {
    let inv_phi = (5.0_f64.sqrt() - 1.0) * 0.5;
    let mut c = b - inv_phi * (b - a);
    let mut d = a + inv_phi * (b - a);
    let mut fc = f(c);
    let mut fd = f(d);

    while (b - a).abs() > tol {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - inv_phi * (b - a);
            fc = f(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + inv_phi * (b - a);
            fd = f(d);
        }
    }

    let x_min = 0.5 * (a + b);
    (x_min, f(x_min))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimizes_parabola() {
        let (x, y) = golden_section_min(|t| (t - 2.5).powi(2) + 3.0, -5.0, 10.0, 1e-8);
        assert!((x - 2.5).abs() < 1e-7);
        assert!((y - 3.0).abs() < 1e-12);
    }
}
