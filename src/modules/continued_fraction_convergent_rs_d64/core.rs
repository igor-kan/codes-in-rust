use crate::errors::ModError;
use crate::types::Convergent;

fn floor_div(a: i64, b: i64) -> i64 {
    let mut quotient = a / b;
    if a % b != 0 && ((a < 0) != (b < 0)) {
        quotient -= 1;
    }
    quotient
}

pub fn to_continued_fraction(mut numerator: i64, mut denominator: i64) -> Result<Vec<i64>, ModError> {
    if denominator == 0 {
        return Err(ModError::InvalidInput("zero denominator"));
    }
    if denominator < 0 {
        numerator = -numerator;
        denominator = -denominator;
    }
    let mut terms = Vec::new();
    while denominator != 0 {
        let term = floor_div(numerator, denominator);
        let remainder = numerator - term * denominator;
        terms.push(term);
        numerator = denominator;
        denominator = remainder;
    }
    Ok(terms)
}

pub fn convergents(terms: &[i64]) -> Result<Vec<Convergent>, ModError> {
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut p2: i128 = 0;
    let mut p1: i128 = 1;
    let mut q2: i128 = 1;
    let mut q1: i128 = 0;
    let mut out = Vec::with_capacity(terms.len());
    for (index, &term) in terms.iter().enumerate() {
        if index > 0 && term <= 0 {
            return Err(ModError::InvalidInput("non-positive interior term"));
        }
        let p = term as i128 * p1 + p2;
        let q = term as i128 * q1 + q2;
        out.push(Convergent { numerator: p, denominator: q });
        p2 = p1;
        p1 = p;
        q2 = q1;
        q1 = q;
    }
    Ok(out)
}

pub fn evaluate(terms: &[i64]) -> Result<Convergent, ModError> {
    convergents(terms)?
        .last()
        .copied()
        .ok_or(ModError::InvalidInput("empty continued fraction"))
}
