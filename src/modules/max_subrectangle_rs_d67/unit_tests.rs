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
fn test_unit_max_subrectangle_rs_d67() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::max_sum_subrectangle;
    let simple = max_sum_subrectangle(&[vec![1, 2], vec![3, 4]]);
    assert_eq!(simple.sum, 10);
    let single = max_sum_subrectangle(&[vec![7]]);
    assert_eq!(single.sum, 7);
    assert_eq!((single.top, single.left, single.bottom, single.right), (0, 0, 0, 0));
    let negative = max_sum_subrectangle(&[vec![-5, -2], vec![-3, -7]]);
    assert_eq!(negative.sum, -2);
    let row = max_sum_subrectangle(&[vec![1, -2, 3, 4, -1]]);
    assert_eq!(row.sum, 7);
    assert_eq!(max_sum_subrectangle(&[]).sum, 0);
    let ragged = max_sum_subrectangle(&[vec![1, 2], vec![3]]);
    assert_eq!(ragged.sum, 0);
    let matrix = [vec![2, -1, 3], vec![-4, 5, -2], vec![1, -3, 4]];
    let best = max_sum_subrectangle(&matrix);
    let mut total = 0i64;
    for r in best.top..=best.bottom {
        for c in best.left..=best.right {
            total += matrix[r][c];
        }
    }
    assert_eq!(total, best.sum);
    assert!(crate::invariants::ensure(true).is_ok());
}
