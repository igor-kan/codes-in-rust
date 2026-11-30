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
fn test_prop_gaussian_gf2_rank_rs_d63() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed: u64 = 0x9e3779b97f4a7c15;
    let mask = 0b111111u64;
    let mut rows = Vec::new();
    for _ in 0..7 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        rows.push(seed & mask);
    }
    let matrix = crate::types::Gf2Matrix::new(rows.clone(), 6).unwrap();
    let rank = matrix.rank();
    assert!(rank <= 6);
    for row in &rows {
        assert!(matrix.contains_row(*row));
    }
    let mut permuted = rows.clone();
    permuted.reverse();
    let rotated = crate::types::Gf2Matrix::new(permuted, 6).unwrap();
    assert_eq!(rotated.rank(), rank);
    for row in &rows {
        assert!(rotated.contains_row(*row));
    }
    assert!(matrix.pivot_columns().len() == rank);
}
