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
fn test_unit_mcs_chordal_recognition_rs_d65() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::maximum_cardinality_search;
    use crate::types::ChordalEdge;
    let path = vec![
        ChordalEdge { u: 0, v: 1 },
        ChordalEdge { u: 1, v: 2 },
        ChordalEdge { u: 2, v: 3 },
    ];
    let path_report = maximum_cardinality_search(4, &path);
    assert!(path_report.is_chordal);
    assert_eq!(path_report.max_clique, 2);
    let cycle = vec![
        ChordalEdge { u: 0, v: 1 },
        ChordalEdge { u: 1, v: 2 },
        ChordalEdge { u: 2, v: 3 },
        ChordalEdge { u: 3, v: 0 },
    ];
    assert!(!maximum_cardinality_search(4, &cycle).is_chordal);
    let bowtie = vec![
        ChordalEdge { u: 0, v: 1 },
        ChordalEdge { u: 1, v: 2 },
        ChordalEdge { u: 2, v: 0 },
        ChordalEdge { u: 2, v: 3 },
        ChordalEdge { u: 3, v: 4 },
        ChordalEdge { u: 4, v: 2 },
    ];
    let bowtie_report = maximum_cardinality_search(5, &bowtie);
    assert!(bowtie_report.is_chordal);
    assert_eq!(bowtie_report.max_clique, 3);
    let complete: Vec<ChordalEdge> = (0..4)
        .flat_map(|i| ((i + 1)..4).map(move |j| ChordalEdge { u: i, v: j }))
        .collect();
    let complete_report = maximum_cardinality_search(4, &complete);
    assert!(complete_report.is_chordal);
    assert_eq!(complete_report.max_clique, 4);
    let empty: Vec<ChordalEdge> = Vec::new();
    let empty_report = maximum_cardinality_search(3, &empty);
    assert!(empty_report.is_chordal);
    assert_eq!(empty_report.max_clique, 1);
    assert_eq!(empty_report.order.len(), 3);
    assert!(crate::invariants::ensure(true).is_ok());
}
