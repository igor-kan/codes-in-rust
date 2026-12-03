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
fn test_unit_merge_sort_tree_rs_d65() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::types::MergeSortTree;
    let tree = MergeSortTree::new(&[5, 1, 3, 2, 4]);
    assert_eq!(tree.count_le(1, 3, 3), 3);
    assert_eq!(tree.count_le(0, 0, 2), 0);
    assert_eq!(tree.count_le(0, 0, 5), 1);
    assert_eq!(tree.kth_smallest(1, 3, 2), Some(2));
    assert_eq!(tree.kth_smallest(0, 4, 3), Some(3));
    assert_eq!(tree.kth_smallest(0, 4, 0), None);
    assert_eq!(tree.kth_smallest(0, 4, 6), None);
    assert_eq!(tree.count_le(4, 2, 9), 0);
    let empty = MergeSortTree::new(&[]);
    assert_eq!(empty.count_le(0, 0, 0), 0);
    assert_eq!(empty.kth_smallest(0, 0, 1), None);
    assert!(crate::invariants::ensure(true).is_ok());
}
