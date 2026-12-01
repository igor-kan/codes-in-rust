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
fn test_unit_closest_pair_divconq_rs_d64() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::types::Point;
    let points = [Point { x: 0, y: 0 }, Point { x: 1, y: 1 }, Point { x: 4, y: 5 }, Point { x: 2, y: 2 }];
    let result = crate::core::closest_pair(&points).unwrap();
    assert_eq!(result.distance_sq, 2);
    assert_ne!(result.first, result.second);
    assert!(result.first < points.len() && result.second < points.len());
    let duplicates = [Point { x: 3, y: 3 }, Point { x: 3, y: 3 }, Point { x: 9, y: 9 }];
    assert_eq!(crate::core::closest_pair(&duplicates).unwrap().distance_sq, 0);
    assert!(crate::core::closest_pair(&[Point { x: 0, y: 0 }]).is_err());
    assert!(crate::invariants::ensure(true).is_ok());
}
