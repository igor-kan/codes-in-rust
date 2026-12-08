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
fn test_unit_triangle_count_rs_d67() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::count_triangles;
    use crate::types::GraphEdge;
    let full = count_triangles(4, &[
        GraphEdge { u: 0, v: 1 }, GraphEdge { u: 0, v: 2 }, GraphEdge { u: 0, v: 3 },
        GraphEdge { u: 1, v: 2 }, GraphEdge { u: 1, v: 3 }, GraphEdge { u: 2, v: 3 },
    ]);
    assert_eq!(full.total, 4);
    for value in &full.per_node {
        assert_eq!(*value, 3);
    }
    let single = count_triangles(3, &[
        GraphEdge { u: 0, v: 1 }, GraphEdge { u: 1, v: 2 }, GraphEdge { u: 0, v: 2 },
    ]);
    assert_eq!(single.total, 1);
    let path = count_triangles(3, &[GraphEdge { u: 0, v: 1 }, GraphEdge { u: 1, v: 2 }]);
    assert_eq!(path.total, 0);
    let noisy = count_triangles(3, &[
        GraphEdge { u: 0, v: 1 }, GraphEdge { u: 1, v: 0 }, GraphEdge { u: 1, v: 2 },
        GraphEdge { u: 2, v: 2 }, GraphEdge { u: 2, v: 0 },
    ]);
    assert_eq!(noisy.total, 1);
    let empty = count_triangles(0, &[]);
    assert_eq!(empty.total, 0);
    assert!(empty.per_node.is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
