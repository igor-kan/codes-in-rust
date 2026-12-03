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
fn test_prop_merge_sort_tree_rs_d65() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::types::MergeSortTree;
    let mut seed: u64 = 42424242;
    for trial in 0..60 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let n = 1 + (seed % 16) as usize;
        let mut values = vec![0i64; n];
        for value in values.iter_mut() {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *value = (seed % 41) as i64 - 20;
        }
        let tree = MergeSortTree::new(&values);
        for _ in 0..10 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mut left = (seed % (n as u64)) as usize;
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mut right = (seed % (n as u64)) as usize;
            if left > right {
                std::mem::swap(&mut left, &mut right);
            }
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let threshold = (seed % 61) as i64 - 30;
            let want_count = values[left..=right]
                .iter()
                .filter(|&&x| x <= threshold)
                .count();
            assert_eq!(tree.count_le(left, right, threshold), want_count, "trial {}", trial);
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let k = 1 + (seed % ((right - left + 1) as u64)) as usize;
            let mut slice = values[left..=right].to_vec();
            slice.sort_unstable();
            assert_eq!(
                tree.kth_smallest(left, right, k),
                Some(slice[k - 1]),
                "trial {} rank {}",
                trial,
                k
            );
        }
    }
}
