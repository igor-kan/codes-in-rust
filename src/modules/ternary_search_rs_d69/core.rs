use crate::types::PeakResult;

pub fn ternary_search_max(values: &[i64]) -> PeakResult {
    let n = values.len();
    if n == 0 {
        return PeakResult { index: -1, value: 0 };
    }
    let mut lo = 0usize;
    let mut hi = n - 1;
    while hi - lo > 2 {
        let m1 = lo + (hi - lo) / 3;
        let m2 = hi - (hi - lo) / 3;
        if values[m1] < values[m2] {
            lo = m1 + 1;
        } else {
            hi = m2 - 1;
        }
    }
    let mut best = lo;
    for i in lo + 1..=hi {
        if values[i] > values[best] {
            best = i;
        }
    }
    PeakResult { index: best as isize, value: values[best] }
}
