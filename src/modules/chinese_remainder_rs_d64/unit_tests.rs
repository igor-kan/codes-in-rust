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
fn test_unit_chinese_remainder_rs_d64() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let solution = crate::core::combine(&[2, 3, 2], &[3, 5, 7]).unwrap();
    assert_eq!(solution, crate::types::CrtSolution { residue: 23, modulus: 105 });
    assert_eq!(crate::core::combine(&[1, 2, 3], &[2, 3, 5]).unwrap().residue, 23);
    let negative = crate::core::combine(&[-1, 2], &[5, 7]).unwrap();
    assert_eq!(negative.residue, 9);
    assert_eq!(negative.modulus, 35);
    assert!(crate::core::combine(&[1, 2], &[4, 6]).is_err());
    assert!(crate::core::combine(&[], &[]).is_err());
    assert!(crate::core::combine(&[1], &[0]).is_err());
    assert!(crate::invariants::ensure(true).is_ok());
}
