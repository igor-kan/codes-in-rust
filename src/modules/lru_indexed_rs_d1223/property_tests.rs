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
fn test_prop_lru_indexed_rs_d1223() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut c = crate::core::LruCache::new(3);
    for i in 1..=10 { c.put(i, i * 5); }
    assert_eq!(c.get(1), None);
    assert_eq!(c.get(10), Some(50));
}
