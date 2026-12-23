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
fn test_prop_bucket_sort_uniform_d73() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::bucket_sort;
let mut seed: u64 = 730600;
for trial in 0..220 {
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let count = (seed % 31) as usize;
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        values.push((seed % 2001) as i64 - 1000);
    }
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let buckets = (seed % 9) as usize;
    let snapshot = values.clone();
    let stats = bucket_sort(&values, buckets);
    assert_eq!(values, snapshot, "trial {trial} input mutated");
    assert_eq!(stats.sorted.len(), count);
    let mut expected = values.clone();
    expected.sort();
    assert_eq!(stats.sorted, expected, "trial {trial} sorted mismatch");
    if count == 0 {
        assert_eq!(stats.bucket_count, 0);
    } else {
        assert_eq!(stats.bucket_count, buckets.max(1));
    }
    for index in 1..stats.sorted.len() {
        assert!(stats.sorted[index - 1] <= stats.sorted[index]);
    }
    let repeated = bucket_sort(&values, buckets);
    assert_eq!(stats, repeated, "trial {trial} determinism");
}
}
