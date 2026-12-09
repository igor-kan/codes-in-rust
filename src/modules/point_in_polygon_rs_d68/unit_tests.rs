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
fn test_unit_point_in_polygon_rs_d68() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::point_in_polygon;
    use crate::types::Pt;
    let square = [
        Pt { x: 0.0, y: 0.0 },
        Pt { x: 4.0, y: 0.0 },
        Pt { x: 4.0, y: 4.0 },
        Pt { x: 0.0, y: 4.0 },
    ];
    assert!(point_in_polygon(&square, Pt { x: 2.0, y: 2.0 }));
    assert!(point_in_polygon(&square, Pt { x: 0.0, y: 0.0 }));
    assert!(point_in_polygon(&square, Pt { x: 4.0, y: 2.0 }));
    assert!(point_in_polygon(&square, Pt { x: 2.0, y: 4.0 }));
    assert!(!point_in_polygon(&square, Pt { x: -1.0, y: 2.0 }));
    assert!(!point_in_polygon(&square, Pt { x: 5.0, y: 2.0 }));
    assert!(!point_in_polygon(&square, Pt { x: 2.0, y: -0.5 }));
    let triangle = [
        Pt { x: 0.0, y: 0.0 },
        Pt { x: 6.0, y: 0.0 },
        Pt { x: 0.0, y: 6.0 },
    ];
    assert!(point_in_polygon(&triangle, Pt { x: 1.0, y: 1.0 }));
    assert!(!point_in_polygon(&triangle, Pt { x: 4.0, y: 4.0 }));
    let degenerate = [Pt { x: 0.0, y: 0.0 }, Pt { x: 1.0, y: 1.0 }];
    assert!(!point_in_polygon(&degenerate, Pt { x: 0.5, y: 0.5 }));
    assert!(crate::invariants::ensure(true).is_ok());
}
