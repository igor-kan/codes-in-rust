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
fn test_unit_zeckendorf_rs_d67() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{fibonacci_table, zeckendorf_represent};
    let zero = zeckendorf_represent(0);
    assert!(zero.indices.is_empty());
    assert_eq!(zero.total, 0);
    let one = zeckendorf_represent(1);
    assert_eq!(one.indices, vec![0]);
    assert_eq!(one.total, 1);
    let ten = zeckendorf_represent(10);
    assert_eq!(ten.total, 10);
    assert_eq!(ten.indices, vec![1, 4]);
    let hundred = zeckendorf_represent(100);
    assert_eq!(hundred.total, 100);
    let fib = fibonacci_table(100);
    let mut sum = 0i64;
    let mut prev: isize = -2;
    for &index in &hundred.indices {
        assert!(index < fib.len());
        assert!((index as isize) - prev >= 2);
        prev = index as isize;
        sum += fib[index];
    }
    assert_eq!(sum, 100);
    let negative = zeckendorf_represent(-7);
    assert!(negative.indices.is_empty());
    assert_eq!(negative.total, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
