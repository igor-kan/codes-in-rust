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
fn test_unit_ryser_permanent_d72() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::permanent;
    assert_eq!(permanent(&[]).value, 1);
    assert_eq!(permanent(&[vec![5]]).value, 5);
    assert_eq!(
        permanent(&[vec![1, 0, 0], vec![0, 1, 0], vec![0, 0, 1]]).value,
        1
    );
    assert_eq!(permanent(&[vec![1, 2], vec![3, 4]]).value, 10);
    assert_eq!(
        permanent(&[vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]).value,
        450
    );
    assert_eq!(
        permanent(&[vec![1, 1, 1], vec![1, 1, 1], vec![1, 1, 1]]).value,
        6
    );
    assert_eq!(permanent(&[vec![-1, 2], vec![3, -4]]).value, 10);
    assert_eq!(permanent(&[vec![0, 1], vec![1, 0]]).value, 1);
    assert_eq!(permanent(&[vec![0, 0], vec![0, 0]]).value, 0);
    assert_eq!(permanent(&[vec![1, 2], vec![3]]).value, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
