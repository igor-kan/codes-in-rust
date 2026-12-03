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
fn test_unit_push_relabel_flow_rs_d65() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::types::FlowNetwork;
    let mut net = FlowNetwork::new(4);
    net.add_edge(0, 1, 3);
    net.add_edge(0, 2, 2);
    net.add_edge(1, 2, 1);
    net.add_edge(1, 3, 2);
    net.add_edge(2, 3, 3);
    assert_eq!(net.max_flow(0, 3), 5);
    let mut blocked = FlowNetwork::new(3);
    blocked.add_edge(0, 1, 4);
    assert_eq!(blocked.max_flow(0, 2), 0);
    let mut same = FlowNetwork::new(2);
    same.add_edge(0, 1, 7);
    assert_eq!(same.max_flow(0, 0), 0);
    let mut parallel = FlowNetwork::new(2);
    parallel.add_edge(0, 1, 4);
    parallel.add_edge(0, 1, 6);
    assert_eq!(parallel.max_flow(0, 1), 10);
    assert!(crate::invariants::ensure(true).is_ok());
}
