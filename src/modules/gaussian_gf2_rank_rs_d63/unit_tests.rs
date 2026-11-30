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
fn test_unit_gaussian_gf2_rank_rs_d63() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let identity = crate::types::Gf2Matrix::new(vec![1, 2, 4], 3).unwrap();
    assert_eq!(identity.rank(), 3);
    assert_eq!(identity.pivot_columns(), vec![0, 1, 2]);
    let dependent = crate::types::Gf2Matrix::new(vec![0b111, 0b001, 0b110], 3).unwrap();
    assert_eq!(dependent.rank(), 2);
    assert!(dependent.contains_row(0b110));
    assert!(!dependent.contains_row(0b100));
    let zero = crate::types::Gf2Matrix::new(vec![0], 3).unwrap();
    assert_eq!(zero.rank(), 0);
    assert!(!zero.contains_row(1));
    assert!(crate::types::Gf2Matrix::new(vec![1], 0).is_err());
    assert!(crate::types::Gf2Matrix::new(vec![1 << 4], 3).is_err());
    assert!(crate::invariants::ensure(true).is_ok());
}
