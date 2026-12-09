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
fn test_unit_jaro_winkler_rs_d68() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::jaro_winkler;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let martha = jaro_winkler(b"MARTHA", b"MARHTA");
    assert!(near(martha.jaro, 0.9444444444444445));
    assert!(near(martha.winkler, 0.9611111111111111));
    let dixon = jaro_winkler(b"DIXON", b"DICKSONX");
    assert!(near(dixon.jaro, 0.7666666666666666));
    assert!(near(dixon.winkler, 0.8133333333333332));
    let identical = jaro_winkler(b"HELLO", b"HELLO");
    assert!(near(identical.jaro, 1.0));
    assert!(near(identical.winkler, 1.0));
    let disjoint = jaro_winkler(b"ABC", b"XYZ");
    assert!(near(disjoint.jaro, 0.0));
    let empty = jaro_winkler(b"", b"");
    assert!(near(empty.winkler, 1.0));
    assert!(crate::invariants::ensure(true).is_ok());
}
