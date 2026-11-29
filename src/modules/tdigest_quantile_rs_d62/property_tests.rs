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
fn test_prop_tdigest_quantile_rs_d62() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut d1 = crate::core::TDigest::new(64.0);
    let mut d2 = crate::core::TDigest::new(64.0);
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed
    };
    for i in 0..600 {
        let v = (next() % 1000) as f64 / 10.0;
        if i % 2 == 0 {
            d1.add(v);
        } else {
            d2.add(v);
        }
    }
    d1.merge(&d2);
    assert_eq!(d1.count(), 600);
    assert!(d1.min() <= d1.max());
    let mut prev = d1.quantile(0.0);
    for step in 1..=40 {
        let v = d1.quantile(step as f64 / 40.0);
        assert!(v >= prev, "merged quantiles not monotone");
        assert!(v >= d1.min() && v <= d1.max());
        prev = v;
    }
    assert!(d1.summary().bins <= 300, "too many centroids: {}", d1.summary().bins);
}
