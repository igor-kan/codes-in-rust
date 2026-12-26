//! General Chinese Remainder Theorem (CRT) solver for arbitrary congruences.

/// Extended Euclidean algorithm returning `(gcd, x, y)` with `a*x + b*y = gcd`.
fn extended_gcd(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 {
        (a, 1, 0)
    } else {
        let (g, x1, y1) = extended_gcd(b, a % b);
        (g, y1, x1 - (a / b) * y1)
    }
}

/// Solves a system of congruences `x ≡ r_i (mod m_i)`.
///
/// Handles non-coprime moduli as well. Returns `Some((r, lcm))` with `0 <= r < lcm`,
/// or `None` if the system has no solution.
pub fn chinese_remainder(congruences: &[(i128, i128)]) -> Option<(i128, i128)> {
    let mut r1 = 0i128;
    let mut m1 = 1i128;
    for &(r2, m2) in congruences {
        assert!(m2 > 0, "moduli must be positive");
        let r2 = r2.rem_euclid(m2);
        let (g, x, _) = extended_gcd(m1, m2);
        let diff = r2 - r1;
        if diff % g != 0 {
            return None;
        }
        let m2_g = m2 / g;
        let k = ((diff / g) % m2_g * (x % m2_g)).rem_euclid(m2_g);
        r1 = (r1 + m1 * k).rem_euclid(m1 * m2_g);
        m1 *= m2_g;
    }
    Some((r1, m1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_coprime_system() {
        let (x, m) = chinese_remainder(&[(2, 3), (3, 5), (2, 7)]).unwrap();
        assert_eq!((x, m), (23, 105));
    }

    #[test]
    fn non_coprime_consistent_and_inconsistent() {
        assert_eq!(chinese_remainder(&[(2, 4), (4, 6)]), Some((10, 12)));
        assert_eq!(chinese_remainder(&[(1, 4), (2, 6)]), None);
    }
}
