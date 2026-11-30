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
fn test_unit_skew_heap_mergeable_rs_d63() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut heap = crate::types::SkewHeap::new();
    for value in [5i64, 1, 9, 3, 7] {
        heap.push(value);
    }
    assert_eq!(heap.len(), 5);
    assert_eq!(heap.peek(), Some(1));
    let mut order = Vec::new();
    while let Some(value) = heap.pop() {
        order.push(value);
    }
    assert_eq!(order, vec![1, 3, 5, 7, 9]);
    assert!(heap.is_empty());
    let mut left = crate::types::SkewHeap::new();
    left.push(4);
    left.push(8);
    let mut right = crate::types::SkewHeap::new();
    right.push(2);
    right.push(6);
    left.merge(right);
    assert_eq!(left.len(), 4);
    let mut merged = Vec::new();
    while let Some(value) = left.pop() {
        merged.push(value);
    }
    assert_eq!(merged, vec![2, 4, 6, 8]);
    assert_eq!(crate::core::heap_sort(&[4, 2, 8, 2]), vec![2, 2, 4, 8]);
    assert_eq!(crate::core::k_smallest(&[9, 1, 5, 3], 2), vec![1, 3]);
    assert!(crate::core::k_smallest(&[1, 2], 5).len() == 2);
    assert!(crate::invariants::ensure(true).is_ok());
}
