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
fn test_unit_grundy_subtraction_rs_d67() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::subtraction_grundy;
    let table = subtraction_grundy(8, &[1, 2]);
    assert_eq!(table.values, vec![0, 1, 2, 0, 1, 2, 0, 1, 2]);
    for i in 0..=8 {
        assert_eq!(table.wins[i], table.values[i] != 0);
    }
    let single = subtraction_grundy(5, &[1]);
    for pile in 0..=5 {
        assert_eq!(single.values[pile], pile % 2);
    }
    let odd = subtraction_grundy(6, &[1, 3]);
    assert_eq!(odd.values, vec![0, 1, 0, 1, 0, 1, 0]);
    let ignored = subtraction_grundy(4, &[0, 2]);
    assert_eq!(ignored.values[1], 0);
    assert_eq!(ignored.values[2], 1);
    assert!(crate::invariants::ensure(true).is_ok());
}
