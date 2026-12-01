use crate::errors::ModError;
use crate::types::{BigUint, KARATSUBA_BASE, KARATSUBA_THRESHOLD};

const BASE: u64 = KARATSUBA_BASE as u64;

fn trim(mut value: Vec<u32>) -> Vec<u32> {
    while value.len() > 1 && *value.last().unwrap() == 0 {
        value.pop();
    }
    value
}

pub fn from_decimal(text: &str) -> Result<BigUint, ModError> {
    let trimmed = text.trim_start_matches('0');
    if trimmed.is_empty() {
        return Ok(BigUint { digits: vec![0] });
    }
    if !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ModError::InvalidInput("decimal digits expected"));
    }
    let mut digits = Vec::new();
    let mut end = trimmed.len();
    while end > 0 {
        let start = end.saturating_sub(9);
        let chunk = &trimmed[start..end];
        let value: u32 = chunk.parse().map_err(|_| ModError::InvalidInput("decimal chunk overflow"))?;
        digits.push(value);
        end = start;
    }
    Ok(BigUint { digits: trim(digits) })
}

pub fn to_decimal(value: &BigUint) -> String {
    if value.digits.is_empty() {
        return "0".to_string();
    }
    let mut out = String::new();
    out.push_str(&value.digits[value.digits.len() - 1].to_string());
    for idx in (0..value.digits.len() - 1).rev() {
        out.push_str(&format!("{:09}", value.digits[idx]));
    }
    out
}

pub fn schoolbook(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() {
        return vec![0];
    }
    let mut accum = vec![0u64; a.len() + b.len() + 1];
    for i in 0..a.len() {
        let mut carry = 0u64;
        for j in 0..b.len() {
            let cur = accum[i + j] + a[i] as u64 * b[j] as u64 + carry;
            accum[i + j] = cur % BASE;
            carry = cur / BASE;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let cur = accum[k] + carry;
            accum[k] = cur % BASE;
            carry = cur / BASE;
            k += 1;
        }
    }
    trim(accum.into_iter().map(|v| v as u32).collect())
}

fn add(a: &[u32], b: &[u32]) -> Vec<u32> {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n + 1);
    let mut carry = 0u64;
    for i in 0..n {
        let x = *a.get(i).unwrap_or(&0) as u64;
        let y = *b.get(i).unwrap_or(&0) as u64;
        let sum = x + y + carry;
        out.push((sum % BASE) as u32);
        carry = sum / BASE;
    }
    if carry > 0 {
        out.push(carry as u32);
    }
    trim(out)
}

fn sub(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0i64;
    for i in 0..a.len() {
        let mut cur = a[i] as i64 - borrow - *b.get(i).unwrap_or(&0) as i64;
        if cur < 0 {
            cur += BASE as i64;
            borrow = 1;
        } else {
            borrow = 0;
        }
        out.push(cur as u32);
    }
    trim(out)
}

fn split(a: &[u32], at: usize) -> (Vec<u32>, Vec<u32>) {
    if a.len() <= at {
        (a.to_vec(), vec![0])
    } else {
        (a[..at].to_vec(), a[at..].to_vec())
    }
}

fn add_shifted(out: &mut Vec<u32>, value: &[u32], shift: usize) {
    if value.is_empty() {
        return;
    }
    if out.len() < shift + value.len() {
        out.resize(shift + value.len(), 0);
    }
    let mut carry = 0u64;
    let mut i = 0usize;
    while i < value.len() || carry > 0 {
        let idx = shift + i;
        if idx >= out.len() {
            out.push(0);
        }
        let addend = if i < value.len() { value[i] as u64 } else { 0 };
        let cur = out[idx] as u64 + addend + carry;
        out[idx] = (cur % BASE) as u32;
        carry = cur / BASE;
        i += 1;
    }
}

pub fn karatsuba(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() {
        return vec![0];
    }
    if a.len() <= KARATSUBA_THRESHOLD || b.len() <= KARATSUBA_THRESHOLD {
        return schoolbook(a, b);
    }
    let at = (a.len().max(b.len()) + 1) / 2;
    let (a0, a1) = split(a, at);
    let (b0, b1) = split(b, at);
    let z0 = karatsuba(&a0, &b0);
    let z2 = karatsuba(&a1, &b1);
    let sum_a = add(&a0, &a1);
    let sum_b = add(&b0, &b1);
    let full = karatsuba(&sum_a, &sum_b);
    let partial = sub(&full, &z0);
    let z1 = sub(&partial, &z2);
    let mut out = z0;
    add_shifted(&mut out, &z1, at);
    add_shifted(&mut out, &z2, 2 * at);
    trim(out)
}

pub fn multiply(a: &BigUint, b: &BigUint) -> BigUint {
    BigUint { digits: karatsuba(&a.digits, &b.digits) }
}
