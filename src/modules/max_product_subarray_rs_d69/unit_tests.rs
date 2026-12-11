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
fn test_unit_max_product_subarray_rs_d69() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::max_product_subarray;
    assert_eq!(max_product_subarray(&[2, 3, -2, 4]), 6);
    assert_eq!(max_product_subarray(&[-2, 0, -1]), 0);
    assert_eq!(max_product_subarray(&[-2, -3, -4]), 12);
    assert_eq!(max_product_subarray(&[2, -5, -2, -4, 3]), 24);
    assert_eq!(max_product_subarray(&[-2]), -2);
    assert_eq!(max_product_subarray(&[0, 2]), 2);
    assert_eq!(max_product_subarray(&[]), 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
