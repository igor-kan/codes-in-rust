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
fn test_unit_konig_min_vertex_cover_d72() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::min_vertex_cover;
    let empty = min_vertex_cover(0, 0, &[]);
    assert_eq!(empty.size, 0);
    assert!(empty.cover_left.is_empty());
    assert!(empty.cover_right.is_empty());
    let single = min_vertex_cover(1, 2, &[(0, 1)]);
    assert_eq!(single.size, 1);
    assert!(single.cover_left[0] || single.cover_right[1]);
    let perfect = min_vertex_cover(
        4,
        4,
        &[(0, 0), (0, 1), (1, 0), (2, 2), (2, 3), (3, 2)],
    );
    assert_eq!(perfect.size, 4);
    let path_edges = [(0usize, 0usize), (1, 0), (1, 1), (2, 1)];
    let path = min_vertex_cover(3, 3, &path_edges);
    assert_eq!(path.size, 2);
    for &(u, v) in &path_edges {
        assert!(path.cover_left[u] || path.cover_right[v]);
    }
    let none = min_vertex_cover(3, 2, &[]);
    assert_eq!(none.size, 0);
    assert!(none.cover_left.iter().all(|&flag| !flag));
    assert!(none.cover_right.iter().all(|&flag| !flag));
    let invalid = min_vertex_cover(2, 2, &[(5, 0), (0, 7), (1, 1)]);
    assert_eq!(invalid.size, 1);
    assert!(crate::invariants::ensure(true).is_ok());
}
