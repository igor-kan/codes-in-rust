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
fn test_unit_spiral_matrix_rs_d69() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::spiral_traverse;
    let square = spiral_traverse(&[vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    assert_eq!(square.rows, 3);
    assert_eq!(square.cols, 3);
    assert_eq!(square.order, vec![1, 2, 3, 6, 9, 8, 7, 4, 5]);
    let wide = spiral_traverse(&[vec![1, 2, 3, 4], vec![5, 6, 7, 8], vec![9, 10, 11, 12]]);
    assert_eq!(wide.order, vec![1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7]);
    let row = spiral_traverse(&[vec![4, 5, 6]]);
    assert_eq!(row.order, vec![4, 5, 6]);
    let column = spiral_traverse(&[vec![4], vec![5], vec![6]]);
    assert_eq!(column.order, vec![4, 5, 6]);
    let empty = spiral_traverse(&[]);
    assert_eq!(empty.rows, 0);
    assert!(empty.order.is_empty());
    let ragged = spiral_traverse(&[vec![1, 2], vec![3]]);
    assert_eq!(ragged.rows, 2);
    assert_eq!(ragged.cols, 0);
    assert!(ragged.order.is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
