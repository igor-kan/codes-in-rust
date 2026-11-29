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
fn test_prop_critbit_tree_rs_d62() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut tr = crate::core::CritBitTree::new();
    let mut seed = 0xabcdef1234567890u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed
    };
    let mut reference = std::collections::HashMap::new();
    let letters = b"abcdef";
    for _ in 0..60 {
        let length = (next() % 6) as usize + 1;
        let mut key = String::new();
        for _ in 0..length {
            key.push(letters[(next() % 6) as usize] as char);
        }
        let val = (next() % 1000) as i64;
        assert!(tr.put(&key, val));
        reference.insert(key, val);
    }
    assert_eq!(tr.size(), reference.len());
    for (key, want) in reference.iter() {
        assert_eq!(tr.get(key), Some(*want), "lookup {key}");
    }
    for prefix in ["", "a", "ab", "abc", "f"] {
        let got = tr.with_prefix(prefix);
        let want = reference.keys().filter(|k| k.starts_with(prefix)).count();
        assert_eq!(got.len(), want, "prefix {prefix}");
        for pair in got.windows(2) {
            assert!(pair[0].key < pair[1].key, "prefix output not sorted");
        }
        for entry in got {
            assert_eq!(reference.get(&entry.key), Some(&entry.val));
        }
    }
}
