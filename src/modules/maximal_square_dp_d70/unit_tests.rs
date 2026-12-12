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
fn test_unit_maximal_square_dp_d70() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::maximal_square;
    let sample = vec![
        vec![1, 0, 1, 0, 0],
        vec![1, 0, 1, 1, 1],
        vec![1, 1, 1, 1, 1],
        vec![1, 0, 0, 1, 0],
    ];
    let got = maximal_square(&sample);
    assert_eq!(got.side, 2);
    assert_eq!(got.area, 4);
    let full = maximal_square(&[vec![1, 1, 1], vec![1, 1, 1], vec![1, 1, 1]]);
    assert_eq!(full.side, 3);
    assert_eq!(full.area, 9);
    assert_eq!(maximal_square(&[vec![0, 0], vec![0, 0]]).area, 0);
    assert_eq!(maximal_square(&[vec![1]]).side, 1);
    assert_eq!(maximal_square(&[]).side, 0);
    assert_eq!(maximal_square(&[vec![1, 1], vec![1]]).side, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
