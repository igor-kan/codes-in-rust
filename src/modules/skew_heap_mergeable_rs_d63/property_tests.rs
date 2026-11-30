#![allow(dead_code)]
mod types;
mod errors;
mod interface;
mod core;
mod validation;
mod fast_path;
mod concurrent;
mod invariants;

#[test]
fn test_prop_skew_heap_mergeable_rs_d63() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed: u64 = 0xdead_beef_cafe_babe;
    let mut values = Vec::new();
    for _ in 0..128 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        values.push((seed >> 35) as i64 - (1i64 << 28));
    }
    let sorted = crate::core::heap_sort(&values);
    let mut expected = values.clone();
    expected.sort_unstable();
    assert_eq!(sorted, expected);
    let mut heap = crate::types::SkewHeap::new();
    for &value in &values {
        heap.push(value);
    }
    assert_eq!(heap.len(), values.len());
    let mut last = i64::MIN;
    let mut popped = 0usize;
    while let Some(value) = heap.pop() {
        assert!(value >= last);
        last = value;
        popped += 1;
    }
    assert_eq!(popped, values.len());
    assert_eq!(heap.len(), 0);
}
