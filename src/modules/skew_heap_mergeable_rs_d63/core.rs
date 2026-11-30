use crate::types::SkewHeap;

pub fn heap_sort(values: &[i64]) -> Vec<i64> {
    let mut heap = SkewHeap::new();
    for &value in values {
        heap.push(value);
    }
    let mut out = Vec::with_capacity(values.len());
    while let Some(value) = heap.pop() {
        out.push(value);
    }
    out
}

pub fn k_smallest(values: &[i64], k: usize) -> Vec<i64> {
    let mut heap = SkewHeap::new();
    for &value in values {
        heap.push(value);
    }
    let mut out = Vec::with_capacity(k.min(values.len()));
    for _ in 0..k {
        match heap.pop() {
            Some(value) => out.push(value),
            None => break,
        }
    }
    out
}
