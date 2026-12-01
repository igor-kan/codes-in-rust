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
fn test_unit_bareiss_determinant_rs_d64() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let second = crate::core::determinant(&[vec![1, 2], vec![3, 4]]).unwrap();
    assert_eq!(second, -2);
    let third = crate::core::determinant(&[vec![6, 1, 1], vec![4, -2, 5], vec![2, 8, 7]]).unwrap();
    assert_eq!(third, -306);
    let singular = crate::core::determinant(&[vec![1, 2], vec![2, 4]]).unwrap();
    assert_eq!(singular, 0);
    assert_eq!(crate::core::determinant(&[]).unwrap(), 1);
    assert_eq!(crate::core::determinant(&[vec![7]]).unwrap(), 7);
    assert!(crate::core::determinant(&[vec![1, 2, 3], vec![4, 5, 6]]).is_err());
    assert!(crate::invariants::ensure(true).is_ok());
}
