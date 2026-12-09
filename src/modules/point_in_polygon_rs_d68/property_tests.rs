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
fn test_prop_point_in_polygon_rs_d68() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::point_in_polygon;
    use crate::types::Pt;
    let square = [
        Pt { x: 0.0, y: 0.0 },
        Pt { x: 4.0, y: 0.0 },
        Pt { x: 4.0, y: 4.0 },
        Pt { x: 0.0, y: 4.0 },
    ];
    for gx in -2..7 {
        for gy in -2..7 {
            let p = Pt { x: gx as f64 + 0.5, y: gy as f64 + 0.5 };
            let want = p.x >= 0.0 && p.x <= 4.0 && p.y >= 0.0 && p.y <= 4.0;
            assert_eq!(point_in_polygon(&square, p), want, "square {gx},{gy}");
        }
    }
    let triangle = [
        Pt { x: 0.0, y: 0.0 },
        Pt { x: 6.0, y: 0.0 },
        Pt { x: 0.0, y: 6.0 },
    ];
    for gx in -1..8 {
        for gy in -1..8 {
            let p = Pt { x: gx as f64 + 0.25, y: gy as f64 + 0.25 };
            let want = p.x >= 0.0 && p.y >= 0.0 && p.x + p.y <= 6.0;
            assert_eq!(point_in_polygon(&triangle, p), want, "triangle {gx},{gy}");
        }
    }
    let far = Pt { x: 1_000.0, y: -1_000.0 };
    assert!(!point_in_polygon(&square, far));
    assert!(!point_in_polygon(&triangle, far));
}
