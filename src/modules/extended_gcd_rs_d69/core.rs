use crate::types::GcdResult;

pub fn extended_gcd(a: i64, b: i64) -> GcdResult {
    let mut old_r = a;
    let mut r = b;
    let mut old_s: i64 = 1;
    let mut s: i64 = 0;
    let mut old_t: i64 = 0;
    let mut t: i64 = 1;
    while r != 0 {
        let q = old_r / r;
        let next_r = old_r - q * r;
        old_r = r;
        r = next_r;
        let next_s = old_s - q * s;
        old_s = s;
        s = next_s;
        let next_t = old_t - q * t;
        old_t = t;
        t = next_t;
    }
    if old_r < 0 {
        GcdResult { gcd: -old_r, x: -old_s, y: -old_t }
    } else {
        GcdResult { gcd: old_r, x: old_s, y: old_t }
    }
}
