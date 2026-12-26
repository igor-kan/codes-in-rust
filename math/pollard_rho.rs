//! Pollard's rho algorithm for finding a non-trivial factor of a composite `u64`.

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Returns a non-trivial divisor of composite `n` using Brent's cycle variant of Pollard's rho.
///
/// Returns `n` itself if `n` is prime or `n <= 1`.
pub fn pollard_rho(n: u64) -> u64 {
    if n <= 1 || n % 2 == 0 {
        return if n % 2 == 0 && n > 2 { 2 } else { n };
    }
    let mut c = 1u64;
    loop {
        let mut x = 2u64;
        let mut y = 2u64;
        let mut d = 1u64;
        while d == 1 {
            x = (mul_mod(x, x, n) + c) % n;
            y = (mul_mod(y, y, n) + c) % n;
            y = (mul_mod(y, y, n) + c) % n;
            d = gcd(x.abs_diff(y), n);
        }
        if d != n {
            return d;
        }
        c += 1;
        if c > 1000 {
            return n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factors_composites() {
        let n = 8051; // 83 * 97
        let f = pollard_rho(n);
        assert!(f == 83 || f == 97);
        assert_eq!(n % f, 0);

        let n2 = 1_000_000_007_u64 * 1_000_000_009_u64;
        let f2 = pollard_rho(n2);
        assert!(f2 == 1_000_000_007 || f2 == 1_000_000_009);
    }
}
