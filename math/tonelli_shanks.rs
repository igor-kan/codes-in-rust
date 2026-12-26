//! Tonelli-Shanks algorithm for modular square roots `x^2 ≡ n (mod p)`.

fn pow_mod(mut base: u64, mut exp: u64, m: u64) -> u64 {
    let mut res = 1u64;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            res = ((res as u128 * base as u128) % m as u128) as u64;
        }
        base = ((base as u128 * base as u128) % m as u128) as u64;
        exp >>= 1;
    }
    res
}

/// Solves `x^2 ≡ n (mod p)` for an odd prime `p`.
///
/// Returns `Some(x)` if `n` is a quadratic residue modulo `p`, or `None` otherwise.
pub fn tonelli_shanks(n: u64, p: u64) -> Option<u64> {
    let n = n % p;
    if n == 0 {
        return Some(0);
    }
    if p == 2 {
        return Some(n);
    }
    // Euler's criterion
    if pow_mod(n, (p - 1) / 2, p) != 1 {
        return None;
    }
    if p % 4 == 3 {
        return Some(pow_mod(n, (p + 1) / 4, p));
    }

    // Factor p - 1 = q * 2^s with q odd
    let mut q = p - 1;
    let mut s = 0u32;
    while q % 2 == 0 {
        q /= 2;
        s += 1;
    }

    // Find a quadratic non-residue z
    let mut z = 2u64;
    while pow_mod(z, (p - 1) / 2, p) != p - 1 {
        z += 1;
    }

    let mut m = s;
    let mut c = pow_mod(z, q, p);
    let mut t = pow_mod(n, q, p);
    let mut r = pow_mod(n, (q + 1) / 2, p);

    while t != 1 {
        let mut i = 1u32;
        let mut tmp = ((t as u128 * t as u128) % p as u128) as u64;
        while tmp != 1 {
            tmp = ((tmp as u128 * tmp as u128) % p as u128) as u64;
            i += 1;
        }
        let b = pow_mod(c, 1u64 << (m - i - 1), p);
        m = i;
        c = ((b as u128 * b as u128) % p as u128) as u64;
        t = ((t as u128 * c as u128) % p as u128) as u64;
        r = ((r as u128 * b as u128) % p as u128) as u64;
    }
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_modular_roots_and_rejects_non_residues() {
        let p = 41u64;
        let x = tonelli_shanks(5, p).unwrap();
        assert_eq!((x * x) % p, 5);
        assert_eq!(tonelli_shanks(3, p), None);

        let p2 = 1_000_000_007u64;
        let r = tonelli_shanks(4, p2).unwrap();
        assert_eq!((r as u128 * r as u128) % p2 as u128, 4);
    }
}
