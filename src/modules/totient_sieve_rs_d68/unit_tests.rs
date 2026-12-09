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
fn test_unit_totient_sieve_rs_d68() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::totient_sieve;
    let table = totient_sieve(19);
    assert_eq!(table.phi[0], 0);
    assert_eq!(table.phi[1], 1);
    assert_eq!(table.phi[2], 1);
    assert_eq!(table.phi[3], 2);
    assert_eq!(table.phi[9], 6);
    assert_eq!(table.phi[10], 4);
    assert_eq!(table.phi[12], 4);
    let empty = totient_sieve(0);
    assert_eq!(empty.phi, vec![0]);
    let one = totient_sieve(1);
    assert_eq!(one.phi, vec![0, 1]);
    for prime in [2usize, 3, 5, 7, 11, 13, 17, 19] {
        assert_eq!(table.phi[prime], prime as u64 - 1);
    }
    assert!(crate::invariants::ensure(true).is_ok());
}
