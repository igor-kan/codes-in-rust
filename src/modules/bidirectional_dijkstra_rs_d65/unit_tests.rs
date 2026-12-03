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
fn test_unit_bidirectional_dijkstra_rs_d65() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::bidirectional_dijkstra;
    use crate::types::WeightedEdge;
    let edges = vec![
        WeightedEdge { from: 0, to: 1, weight: 2 },
        WeightedEdge { from: 0, to: 2, weight: 5 },
        WeightedEdge { from: 1, to: 2, weight: 1 },
        WeightedEdge { from: 2, to: 3, weight: 2 },
        WeightedEdge { from: 1, to: 3, weight: 7 },
    ];
    assert_eq!(bidirectional_dijkstra(4, &edges, 0, 3).distance, Some(5));
    assert_eq!(bidirectional_dijkstra(4, &edges, 3, 0).distance, None);
    assert_eq!(bidirectional_dijkstra(4, &edges, 2, 2).distance, Some(0));
    assert_eq!(bidirectional_dijkstra(0, &edges, 0, 0).distance, None);
    let none = vec![WeightedEdge { from: 0, to: 1, weight: 9 }];
    assert_eq!(bidirectional_dijkstra(3, &none, 0, 2).distance, None);
    assert!(crate::invariants::ensure(true).is_ok());
}
