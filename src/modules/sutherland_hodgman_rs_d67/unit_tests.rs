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
fn test_unit_sutherland_hodgman_rs_d67() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::clip_polygon;
    use crate::types::PolyPoint;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let area = |poly: &[PolyPoint]| -> f64 {
        if poly.len() < 3 {
            return 0.0;
        }
        let mut s = 0.0;
        for i in 0..poly.len() {
            let j = (i + 1) % poly.len();
            s += poly[i].x * poly[j].y - poly[j].x * poly[i].y;
        }
        s.abs() / 2.0
    };
    let box_poly = [
        PolyPoint { x: 0.0, y: 0.0 }, PolyPoint { x: 10.0, y: 0.0 },
        PolyPoint { x: 10.0, y: 10.0 }, PolyPoint { x: 0.0, y: 10.0 },
    ];
    let same = clip_polygon(&box_poly, 0.0, 0.0, 10.0, 10.0);
    assert!(same.inside);
    assert!(same.vertices.len() >= 4);
    assert!(near(area(&same.vertices), 100.0));
    let inner = [
        PolyPoint { x: 2.0, y: 2.0 }, PolyPoint { x: 8.0, y: 2.0 },
        PolyPoint { x: 8.0, y: 8.0 }, PolyPoint { x: 2.0, y: 8.0 },
    ];
    let kept = clip_polygon(&inner, 0.0, 0.0, 10.0, 10.0);
    assert!(kept.inside);
    assert!(kept.vertices.len() >= 4);
    assert!(near(area(&kept.vertices), 36.0));
    let crossing = [
        PolyPoint { x: -5.0, y: -5.0 }, PolyPoint { x: 5.0, y: -5.0 },
        PolyPoint { x: 5.0, y: 5.0 }, PolyPoint { x: -5.0, y: 5.0 },
    ];
    let trimmed = clip_polygon(&crossing, 0.0, 0.0, 10.0, 10.0);
    assert!(trimmed.inside);
    assert!(near(area(&trimmed.vertices), 25.0));
    for p in &trimmed.vertices {
        assert!(p.x >= -1e-9 && p.x <= 10.0 + 1e-9 && p.y >= -1e-9 && p.y <= 10.0 + 1e-9);
    }
    let outside = [
        PolyPoint { x: 20.0, y: 20.0 }, PolyPoint { x: 30.0, y: 20.0 },
        PolyPoint { x: 30.0, y: 30.0 },
    ];
    let gone = clip_polygon(&outside, 0.0, 0.0, 10.0, 10.0);
    assert!(!gone.inside);
    assert!(gone.vertices.is_empty());
    let inverted = clip_polygon(&box_poly, 10.0, 0.0, 0.0, 10.0);
    assert!(!inverted.inside);
    assert!(inverted.vertices.is_empty());
    let empty = clip_polygon(&[], 0.0, 0.0, 10.0, 10.0);
    assert!(!empty.inside);
    assert!(empty.vertices.is_empty());
    assert!(crate::invariants::ensure(true).is_ok());
}
