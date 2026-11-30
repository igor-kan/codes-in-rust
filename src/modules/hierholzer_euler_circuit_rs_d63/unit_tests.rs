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
fn test_unit_hierholzer_euler_circuit_rs_d63() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let edges = [
        crate::types::DirectedEdge { from: 0, to: 1 },
        crate::types::DirectedEdge { from: 1, to: 2 },
        crate::types::DirectedEdge { from: 2, to: 0 },
    ];
    let circuit = crate::core::eulerian_circuit(3, &edges).unwrap();
    assert_eq!(circuit, vec![0, 1, 2, 0]);
    let loop_edge = [crate::types::DirectedEdge { from: 0, to: 0 }];
    assert_eq!(crate::core::eulerian_circuit(1, &loop_edge).unwrap(), vec![0, 0]);
    assert_eq!(crate::core::eulerian_circuit(1, &[]).unwrap(), vec![0]);
    assert!(crate::core::eulerian_circuit(2, &[crate::types::DirectedEdge { from: 0, to: 1 }]).is_err());
    let split = [
        crate::types::DirectedEdge { from: 0, to: 1 },
        crate::types::DirectedEdge { from: 1, to: 0 },
        crate::types::DirectedEdge { from: 2, to: 3 },
        crate::types::DirectedEdge { from: 3, to: 2 },
    ];
    assert!(crate::core::eulerian_circuit(4, &split).is_err());
    assert!(crate::core::eulerian_circuit(2, &[crate::types::DirectedEdge { from: 0, to: 5 }]).is_err());
    assert!(crate::invariants::ensure(true).is_ok());
}
