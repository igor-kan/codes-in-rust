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
fn test_prop_sutherland_hodgman_rs_d67() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::clip_polygon;
    use crate::types::PolyPoint;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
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
    let mut seed: u64 = 90210;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x1 = ((seed % 60) as i64 - 30) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let y1 = ((seed % 60) as i64 - 30) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x2 = x1 + 1.0 + (seed % 30) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let y2 = y1 + 1.0 + (seed % 30) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cx1 = ((seed % 40) as i64 - 20) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cy1 = ((seed % 40) as i64 - 20) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cx2 = cx1 + 1.0 + (seed % 25) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let cy2 = cy1 + 1.0 + (seed % 25) as f64;
        let poly = [
            PolyPoint { x: x1, y: y1 }, PolyPoint { x: x2, y: y1 },
            PolyPoint { x: x2, y: y2 }, PolyPoint { x: x1, y: y2 },
        ];
        let result = clip_polygon(&poly, cx1, cy1, cx2, cy2);
        let overlap_w = (x2.min(cx2) - x1.max(cx1)).max(0.0);
        let overlap_h = (y2.min(cy2) - y1.max(cy1)).max(0.0);
        let want = overlap_w * overlap_h;
        if !result.inside {
            assert!(want <= 1e-9, "trial {trial} rejected positive overlap {want}");
            continue;
        }
        assert!(near(area(&result.vertices), want), "trial {trial} area mismatch");
        for p in &result.vertices {
            assert!(
                p.x >= cx1 - 1e-6 && p.x <= cx2 + 1e-6 && p.y >= cy1 - 1e-6 && p.y <= cy2 + 1e-6,
                "trial {trial} vertex outside"
            );
        }
        let again = clip_polygon(&result.vertices, cx1, cy1, cx2, cy2);
        assert!(near(area(&again.vertices), area(&result.vertices)), "trial {trial} idempotence");
    }
}
