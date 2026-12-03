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
fn test_unit_ahul_tree_isomorphism_rs_d65() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{rooted_canonical, trees_isomorphic};
    use crate::types::TreeEdge;
    let path = vec![
        TreeEdge { u: 0, v: 1 },
        TreeEdge { u: 1, v: 2 },
        TreeEdge { u: 2, v: 3 },
    ];
    let relabeled = vec![
        TreeEdge { u: 3, v: 2 },
        TreeEdge { u: 2, v: 1 },
        TreeEdge { u: 1, v: 0 },
    ];
    let same = trees_isomorphic(4, &path, 4, &relabeled);
    assert!(same.isomorphic);
    assert_eq!(same.canonical_a, same.canonical_b);
    let star = vec![
        TreeEdge { u: 0, v: 1 },
        TreeEdge { u: 0, v: 2 },
        TreeEdge { u: 0, v: 3 },
    ];
    assert!(!trees_isomorphic(4, &path, 4, &star).isomorphic);
    let empty: Vec<TreeEdge> = Vec::new();
    assert!(trees_isomorphic(0, &empty, 0, &empty).isomorphic);
    let single = trees_isomorphic(1, &empty, 1, &empty);
    assert!(single.isomorphic);
    assert_eq!(single.center_count, 1);
    assert_eq!(rooted_canonical(4, &path, 0), "(((())))");
    assert!(crate::invariants::ensure(true).is_ok());
}
