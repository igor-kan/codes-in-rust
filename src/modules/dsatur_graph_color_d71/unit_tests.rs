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
fn test_unit_dsatur_graph_color_d71() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::dsatur_color;
    let empty = dsatur_color(0, &[]);
    assert_eq!(empty.color_count, 0);
    assert!(empty.colors.is_empty());
    let edgeless = dsatur_color(3, &[]);
    assert_eq!(edgeless.color_count, 1);
    assert_eq!(edgeless.colors, vec![0, 0, 0]);
    let complete = dsatur_color(
        4,
        &[(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)],
    );
    assert_eq!(complete.color_count, 4);
    assert_eq!(complete.colors, vec![0, 1, 2, 3]);
    let cycle_edges = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 0)];
    let cycle = dsatur_color(5, &cycle_edges);
    assert_eq!(cycle.color_count, 3);
    for &(u, v) in &cycle_edges {
        assert_ne!(cycle.colors[u], cycle.colors[v]);
    }
    let path = dsatur_color(3, &[(0, 1), (1, 2)]);
    assert_eq!(path.color_count, 2);
    assert_eq!(path.colors[0], path.colors[2]);
    let star = dsatur_color(4, &[(0, 1), (0, 2), (0, 3)]);
    assert_eq!(star.color_count, 2);
    assert!(crate::invariants::ensure(true).is_ok());
}
