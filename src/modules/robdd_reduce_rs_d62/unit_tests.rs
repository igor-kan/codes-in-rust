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
fn test_unit_robdd_reduce_rs_d62() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut r = crate::core::Robdd::new(3);
    let x0 = r.variable(0);
    let x1 = r.variable(1);
    let x2 = r.variable(2);
    let partial = r.and(x0, x1);
    let all = r.and(partial, x2);
    assert_eq!(r.sat_count(all), 1);
    assert!(r.evaluate(all, &[true, true, true]));
    assert!(!r.evaluate(all, &[true, false, true]));
    let nx0 = r.not(x0);
    let excluded_middle = r.or(x0, nx0);
    assert_eq!(excluded_middle, crate::types::BDD_TRUE);
    let contradiction = r.and(x0, nx0);
    assert_eq!(contradiction, crate::types::BDD_FALSE);
    let tail = r.xor(x1, x2);
    let parity = r.xor(x0, tail);
    assert_eq!(r.sat_count(parity), 4);
    let either01 = r.or(x0, x1);
    assert_eq!(r.sat_count(either01), 6);
    let lhs = r.and(x0, x1);
    let nx1 = r.not(x1);
    let negated = r.or(nx0, nx1);
    let rhs = r.not(negated);
    assert_eq!(lhs, rhs);
    for mask in 0..8usize {
        let assignment = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0];
        assert_eq!(r.evaluate(lhs, &assignment), r.evaluate(rhs, &assignment));
    }
    assert_eq!(r.variable(9), crate::types::BDD_FALSE);
    assert_eq!(r.stats().vars, 3);
    assert!(crate::invariants::ensure(true).is_ok());
}
