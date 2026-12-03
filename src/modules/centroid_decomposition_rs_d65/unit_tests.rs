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
fn test_unit_centroid_decomposition_rs_d65() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::count_pairs_within;
    use crate::types::CentroidEdge;
    let path = vec![
        CentroidEdge { u: 0, v: 1 },
        CentroidEdge { u: 1, v: 2 },
        CentroidEdge { u: 2, v: 3 },
        CentroidEdge { u: 3, v: 4 },
    ];
    let two = count_pairs_within(5, &path, 2);
    assert_eq!(two.pairs_within, 7);
    let star = vec![
        CentroidEdge { u: 0, v: 1 },
        CentroidEdge { u: 0, v: 2 },
        CentroidEdge { u: 0, v: 3 },
    ];
    assert_eq!(count_pairs_within(4, &star, 2).pairs_within, 6);
    let single: Vec<CentroidEdge> = Vec::new();
    assert_eq!(count_pairs_within(1, &single, 0).pairs_within, 0);
    assert_eq!(count_pairs_within(0, &single, 3).pairs_within, 0);
    let report = count_pairs_within(5, &path, 4);
    assert_eq!(report.centroid_depth.len(), 5);
    assert_eq!(report.centroid_parent.len(), 5);
    assert!(report.centroid_parent.contains(&usize::MAX));
    assert!(crate::invariants::ensure(true).is_ok());
}
