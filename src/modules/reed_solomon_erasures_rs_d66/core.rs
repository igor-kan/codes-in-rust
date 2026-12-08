use crate::types::RsLayout;

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut product = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            product ^= a;
        }
        let high = a & 0x80;
        a <<= 1;
        if high != 0 {
            a ^= 0x1d;
        }
        b >>= 1;
    }
    product
}

fn gf_pow(mut base: u8, mut exponent: u32) -> u8 {
    let mut result = 1u8;
    while exponent > 0 {
        if exponent & 1 != 0 {
            result = gf_mul(result, base);
        }
        base = gf_mul(base, base);
        exponent >>= 1;
    }
    result
}

fn gf_inv(a: u8) -> Option<u8> {
    if a == 0 {
        return None;
    }
    Some(gf_pow(a, 254))
}

fn rs_eval(xs: &[u8], ys: &[u8], x: u8) -> u8 {
    let mut acc = 0u8;
    for i in 0..xs.len() {
        let mut numerator = 1u8;
        let mut denominator = 1u8;
        for j in 0..xs.len() {
            if i == j {
                continue;
            }
            numerator = gf_mul(numerator, x ^ xs[j]);
            denominator = gf_mul(denominator, xs[i] ^ xs[j]);
        }
        if let Some(inverse) = gf_inv(denominator) {
            acc ^= gf_mul(ys[i], gf_mul(numerator, inverse));
        }
    }
    acc
}

pub fn rs_encode(layout: RsLayout, message: &[u8]) -> Vec<u8> {
    let n = layout.n;
    let k = layout.k;
    if n == 0 || k == 0 || k > n || n > 256 || message.len() < k {
        return Vec::new();
    }
    let xs: Vec<u8> = (0..k).map(|i| i as u8).collect();
    let ys: Vec<u8> = message[..k].to_vec();
    (0..n).map(|t| rs_eval(&xs, &ys, t as u8)).collect()
}

pub fn rs_decode(layout: RsLayout, received: &[u8], erased: &[bool]) -> Option<Vec<u8>> {
    let n = layout.n;
    let k = layout.k;
    if n == 0 || k == 0 || k > n || received.len() < n {
        return None;
    }
    let mut present: Vec<usize> = Vec::with_capacity(n);
    for i in 0..n {
        if i < erased.len() && erased[i] {
            continue;
        }
        present.push(i);
    }
    if present.len() < k {
        return None;
    }
    let xs: Vec<u8> = present[..k].iter().map(|&i| i as u8).collect();
    let ys: Vec<u8> = present[..k].iter().map(|&i| received[i]).collect();
    let out: Vec<u8> = (0..n).map(|t| rs_eval(&xs, &ys, t as u8)).collect();
    for &index in &present {
        if out[index] != received[index] {
            return None;
        }
    }
    Some(out)
}
