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
fn test_unit_patience_lis_rs_d63() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let data = [10i64, 9, 2, 5, 3, 7, 101, 18];
    let sol = crate::core::longest_increasing(&data);
    assert_eq!(sol.length, 4);
    assert_eq!(sol.indices.len(), 4);
    let values: Vec<i64> = sol.indices.iter().map(|&i| data[i]).collect();
    assert!(values.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(crate::core::longest_increasing(&[]).length, 0);
    assert_eq!(crate::core::longest_increasing(&[5, 5, 5]).length, 1);
    assert_eq!(crate::core::longest_increasing(&[1, 2, 3, 4]).indices, vec![0, 1, 2, 3]);
    assert!(crate::invariants::ensure(true).is_ok());
}
