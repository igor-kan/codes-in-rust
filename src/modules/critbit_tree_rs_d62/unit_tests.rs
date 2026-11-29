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
fn test_unit_critbit_tree_rs_d62() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut tr = crate::core::CritBitTree::new();
    for (key, val) in [("car", 1i64), ("cart", 2), ("cat", 3), ("dog", 4), ("do", 5)] {
        assert!(tr.put(key, val));
    }
    assert_eq!(tr.size(), 5);
    assert_eq!(tr.get("cart"), Some(2));
    assert_eq!(tr.get("ca"), None);
    let keys: Vec<String> = tr.with_prefix("car").into_iter().map(|m| m.key).collect();
    assert_eq!(keys, vec!["car".to_string(), "cart".to_string()]);
    assert!(tr.put("car", 11));
    assert_eq!(tr.size(), 5);
    assert_eq!(tr.get("car"), Some(11));
    assert_eq!(tr.with_prefix("ca").len(), 3);
    assert_eq!(tr.with_prefix("").len(), 5);
    assert_eq!(tr.with_prefix("zzz").len(), 0);
    assert!(!tr.put("bad\u{0}key", 1));
    assert!(crate::invariants::ensure(true).is_ok());
}
