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
fn test_unit_polygon_triangulation_dp_d72() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::min_triangulation_cost;
    let empty = min_triangulation_cost(&[]);
    assert_eq!(empty.cost, 0);
    assert_eq!(empty.triangles, 0);
    let edge = min_triangulation_cost(&[7, 9]);
    assert_eq!(edge.cost, 0);
    assert_eq!(edge.triangles, 0);
    let triangle = min_triangulation_cost(&[1, 2, 3]);
    assert_eq!(triangle.cost, 6);
    assert_eq!(triangle.triangles, 1);
    assert_eq!(min_triangulation_cost(&[2, 2, 2]).cost, 8);
    let square = min_triangulation_cost(&[1, 1, 1, 1]);
    assert_eq!(square.cost, 2);
    assert_eq!(square.triangles, 2);
    let quad = min_triangulation_cost(&[1, 2, 3, 4]);
    assert_eq!(quad.cost, 18);
    let pentagon = min_triangulation_cost(&[1, 2, 3, 4, 5]);
    assert_eq!(pentagon.cost, 38);
    assert_eq!(pentagon.triangles, 3);
    let angled = min_triangulation_cost(&[3, 1, 4, 2, 5]);
    assert_eq!(angled.cost, 33);
    let irregular = min_triangulation_cost(&[2, 3, 1, 4, 2, 6]);
    assert_eq!(irregular.cost, 38);
    assert_eq!(irregular.triangles, 4);
    assert!(crate::invariants::ensure(true).is_ok());
}
