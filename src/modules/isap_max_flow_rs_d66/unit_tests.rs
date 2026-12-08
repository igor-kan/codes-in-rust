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
fn test_unit_isap_max_flow_rs_d66() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::isap_max_flow;
    use crate::types::FlowEdge;
    let diamond = [
        FlowEdge { from: 0, to: 1, cap: 3 },
        FlowEdge { from: 0, to: 2, cap: 2 },
        FlowEdge { from: 1, to: 2, cap: 1 },
        FlowEdge { from: 1, to: 3, cap: 2 },
        FlowEdge { from: 2, to: 3, cap: 3 },
    ];
    assert_eq!(isap_max_flow(4, 0, 3, &diamond).max_flow, 5);
    let path = [
        FlowEdge { from: 0, to: 1, cap: 7 },
        FlowEdge { from: 1, to: 2, cap: 3 },
        FlowEdge { from: 2, to: 3, cap: 5 },
    ];
    assert_eq!(isap_max_flow(4, 0, 3, &path).max_flow, 3);
    assert_eq!(isap_max_flow(3, 0, 2, &[FlowEdge { from: 0, to: 1, cap: 9 }]).max_flow, 0);
    assert_eq!(isap_max_flow(1, 0, 0, &[]).max_flow, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
