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
fn test_unit_lru_indexed_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut c = crate::core::LruCache::new(2);
    c.put(1, 10); c.put(2, 20);
    assert_eq!(c.get(1), Some(10));
    c.put(3, 30);
    assert_eq!(c.get(2), None);
    assert_eq!(c.get(3), Some(30));
    assert!(crate::invariants::ensure(true).is_ok());
}
