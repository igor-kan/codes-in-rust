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
fn test_unit_bellman_ford_rs_d1224() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let d = crate::core::bellman_ford(4, 0, &[(0,1,4),(0,2,5),(2,1,-2),(1,3,1)]).unwrap();
    assert_eq!(d[1], 3);
    assert_eq!(d[3], 4);
    assert!(crate::invariants::ensure(true).is_ok());
}
