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
fn test_prop_hierholzer_euler_circuit_rs_d63() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let edges = [
        crate::types::DirectedEdge { from: 0, to: 1 },
        crate::types::DirectedEdge { from: 1, to: 2 },
        crate::types::DirectedEdge { from: 2, to: 3 },
        crate::types::DirectedEdge { from: 3, to: 0 },
        crate::types::DirectedEdge { from: 0, to: 2 },
        crate::types::DirectedEdge { from: 2, to: 0 },
    ];
    let circuit = crate::core::eulerian_circuit(4, &edges).unwrap();
    assert_eq!(circuit.len(), edges.len() + 1);
    assert_eq!(circuit.first(), circuit.last());
    let mut used = vec![false; edges.len()];
    for pair in circuit.windows(2) {
        let mut matched = false;
        for (id, edge) in edges.iter().enumerate() {
            if !used[id] && edge.from == pair[0] && edge.to == pair[1] {
                used[id] = true;
                matched = true;
                break;
            }
        }
        assert!(matched);
    }
    assert!(used.iter().all(|&flag| flag));
    assert!(crate::core::eulerian_circuit(0, &[]).is_err());
}
