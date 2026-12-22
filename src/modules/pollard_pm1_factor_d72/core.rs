use crate::types::Pm1Result;

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn mul_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 * b as u128) % (modulus as u128)) as u64
}

fn pow_mod(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut result = 1 % modulus;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            result = mul_mod(result, base, modulus);
        }
        base = mul_mod(base, base, modulus);
        exp >>= 1;
    }
    result
}

pub fn pollard_pm1_factor(n: u64, bound: u64) -> Pm1Result {
    if n <= 1 {
        return Pm1Result { factor: None, steps: 0 };
    }
    if n % 2 == 0 {
        return Pm1Result { factor: Some(2), steps: 0 };
    }
    let mut a: u64 = 2 % n;
    let mut steps: u32 = 0;
    for j in 2..=bound {
        a = pow_mod(a, j, n);
        steps = steps.saturating_add(1);
        let d = gcd(a.wrapping_sub(1), n);
        if d > 1 && d < n {
            return Pm1Result { factor: Some(d), steps };
        }
        if d == n {
            return Pm1Result { factor: None, steps };
        }
    }
    Pm1Result { factor: None, steps }
}
