use crate::types::LisSolution;

pub fn longest_increasing(xs: &[i64]) -> LisSolution {
    if xs.is_empty() {
        return LisSolution { length: 0, indices: Vec::new() };
    }
    let mut tails: Vec<usize> = Vec::new();
    let mut prev: Vec<usize> = vec![usize::MAX; xs.len()];
    for i in 0..xs.len() {
        let pos = tails.partition_point(|&j| xs[j] < xs[i]);
        if pos > 0 {
            prev[i] = tails[pos - 1];
        }
        if pos == tails.len() {
            tails.push(i);
        } else {
            tails[pos] = i;
        }
    }
    let mut indices = Vec::with_capacity(tails.len());
    let mut cursor = match tails.last() {
        Some(&value) => value,
        None => 0,
    };
    loop {
        indices.push(cursor);
        if prev[cursor] == usize::MAX {
            break;
        }
        cursor = prev[cursor];
    }
    indices.reverse();
    LisSolution { length: indices.len(), indices }
}
