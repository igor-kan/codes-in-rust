use crate::types::BwtResult;

pub fn bwt_encode(input: &[u8]) -> BwtResult {
    let n = input.len();
    if n == 0 {
        return BwtResult { data: Vec::new(), primary: 0 };
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| {
        for k in 0..n {
            let a = input[(i + k) % n];
            let b = input[(j + k) % n];
            if a != b {
                return a.cmp(&b);
            }
        }
        i.cmp(&j)
    });
    let data: Vec<u8> = order.iter().map(|&i| input[(i + n - 1) % n]).collect();
    let primary = order.iter().position(|&i| i == 0).unwrap_or(0);
    BwtResult { data, primary }
}

pub fn bwt_decode(encoded: &[u8], primary: usize) -> Vec<u8> {
    let n = encoded.len();
    if n == 0 {
        return Vec::new();
    }
    let mut counts = [0usize; 256];
    for &c in encoded {
        counts[c as usize] += 1;
    }
    let mut starts = [0usize; 256];
    let mut acc = 0usize;
    for i in 0..256 {
        starts[i] = acc;
        acc += counts[i];
    }
    let mut occ = [0usize; 256];
    let mut lf = vec![0usize; n];
    for (row, &c) in encoded.iter().enumerate() {
        let ci = c as usize;
        lf[row] = starts[ci] + occ[ci];
        occ[ci] += 1;
    }
    let mut out = vec![0u8; n];
    let mut row = primary.min(n - 1);
    for k in (0..n).rev() {
        out[k] = encoded[row];
        row = lf[row];
    }
    out
}
