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
fn test_unit_sorted_matrix_kth_d72() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::kth_smallest_in_sorted_matrix;
    let empty: Vec<Vec<i64>> = vec![];
    assert!(kth_smallest_in_sorted_matrix(&empty, 1).is_none());
    let matrix = vec![
        vec![1, 5, 9],
        vec![10, 11, 13],
        vec![12, 13, 15],
    ];
    assert_eq!(
        kth_smallest_in_sorted_matrix(&matrix, 1).map(|r| r.value),
        Some(1)
    );
    assert_eq!(
        kth_smallest_in_sorted_matrix(&matrix, 5).map(|r| r.value),
        Some(11)
    );
    assert_eq!(
        kth_smallest_in_sorted_matrix(&matrix, 8).map(|r| r.value),
        Some(13)
    );
    assert_eq!(
        kth_smallest_in_sorted_matrix(&matrix, 9).map(|r| r.value),
        Some(15)
    );
    assert!(kth_smallest_in_sorted_matrix(&matrix, 0).is_none());
    assert!(kth_smallest_in_sorted_matrix(&matrix, 10).is_none());
    let single = vec![vec![-7]];
    let got = kth_smallest_in_sorted_matrix(&single, 1).unwrap();
    assert_eq!(got.value, -7);
    assert_eq!(got.probes, 0);
    let duplicate = vec![vec![2, 2], vec![2, 2]];
    assert_eq!(
        kth_smallest_in_sorted_matrix(&duplicate, 3).map(|r| r.value),
        Some(2)
    );
    let unsorted = vec![vec![1, 2], vec![4, 3]];
    assert!(kth_smallest_in_sorted_matrix(&unsorted, 1).is_none());
    let ragged = vec![vec![1, 2], vec![3]];
    assert!(kth_smallest_in_sorted_matrix(&ragged, 1).is_none());
    let negatives = vec![
        vec![-9, -4, -1],
        vec![-8, -3, 0],
        vec![-7, -2, 5],
    ];
    assert_eq!(
        kth_smallest_in_sorted_matrix(&negatives, 4).map(|r| r.value),
        Some(-4)
    );
    let probed = kth_smallest_in_sorted_matrix(&matrix, 5).unwrap();
    assert!(probed.probes > 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
