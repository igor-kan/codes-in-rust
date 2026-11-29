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
fn test_unit_tdigest_quantile_rs_d62() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut d = crate::core::TDigest::new(100.0);
    for i in 1..=1000 {
        d.add(i as f64);
    }
    assert_eq!(d.count(), 1000);
    assert_eq!(d.min(), 1.0);
    assert_eq!(d.max(), 1000.0);
    let median = d.quantile(0.5);
    assert!((median - 500.0).abs() < 30.0, "median {median}");
    let mut prev = d.quantile(0.0);
    for step in 1..=20 {
        let v = d.quantile(step as f64 / 20.0);
        assert!(v >= prev, "quantiles not monotone");
        assert!(v >= d.min() && v <= d.max(), "quantile escaped bounds");
        prev = v;
    }
    assert_eq!(d.quantile(0.0), 1.0);
    assert_eq!(d.quantile(1.0), 1000.0);
    assert!(crate::core::TDigest::new(50.0).quantile(0.5).is_nan());
    let mut single = crate::core::TDigest::new(50.0);
    for _ in 0..25 {
        single.add(7.0);
    }
    for step in 1..10 {
        assert_eq!(single.quantile(step as f64 / 10.0), 7.0);
    }
    assert!(single.summary().bins <= 25);
    assert!(crate::invariants::ensure(true).is_ok());
}
