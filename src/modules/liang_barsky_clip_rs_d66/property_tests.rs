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
fn test_prop_liang_barsky_clip_rs_d66() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::liang_barsky_clip;
    use crate::types::ClipPoint;
    let slab = |xmin: f64, ymin: f64, xmax: f64, ymax: f64, p0: ClipPoint, p1: ClipPoint| -> Option<(f64, f64)> {
        let dx = p1.x - p0.x;
        let dy = p1.y - p0.y;
        let mut lo = 0.0f64;
        let mut hi = 1.0f64;
        if dx == 0.0 {
            if p0.x < xmin || p0.x > xmax {
                return None;
            }
        } else {
            let mut a = (xmin - p0.x) / dx;
            let mut b = (xmax - p0.x) / dx;
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            if a > lo {
                lo = a;
            }
            if b < hi {
                hi = b;
            }
            if lo > hi {
                return None;
            }
        }
        if dy == 0.0 {
            if p0.y < ymin || p0.y > ymax {
                return None;
            }
        } else {
            let mut a = (ymin - p0.y) / dy;
            let mut b = (ymax - p0.y) / dy;
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            if a > lo {
                lo = a;
            }
            if b < hi {
                hi = b;
            }
            if lo > hi {
                return None;
            }
        }
        Some((lo, hi))
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let mut seed: u64 = 31415926;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let xmin = ((seed % 10) as i64 - 5) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let ymin = ((seed % 10) as i64 - 5) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let w = 1.0 + (seed % 15) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let h = 1.0 + (seed % 15) as f64;
        let xmax = xmin + w;
        let ymax = ymin + h;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x0 = ((seed % 40) as i64 - 20) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let y0 = ((seed % 40) as i64 - 20) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x1 = ((seed % 40) as i64 - 20) as f64;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let y1 = ((seed % 40) as i64 - 20) as f64;
        let p0 = ClipPoint { x: x0, y: y0 };
        let p1 = ClipPoint { x: x1, y: y1 };
        let want = slab(xmin, ymin, xmax, ymax, p0, p1);
        let got = liang_barsky_clip(xmin, ymin, xmax, ymax, p0, p1);
        match (got, want) {
            (None, None) => {}
            (Some(seg), Some((lo, hi))) => {
                assert!(near(seg.start.x, x0 + lo * (x1 - x0)), "trial {trial}");
                assert!(near(seg.start.y, y0 + lo * (y1 - y0)), "trial {trial}");
                assert!(near(seg.end.x, x0 + hi * (x1 - x0)), "trial {trial}");
                assert!(near(seg.end.y, y0 + hi * (y1 - y0)), "trial {trial}");
                assert!(seg.start.x >= xmin - 1e-6 && seg.start.x <= xmax + 1e-6, "trial {trial}");
                assert!(seg.end.x >= xmin - 1e-6 && seg.end.x <= xmax + 1e-6, "trial {trial}");
                assert!(seg.start.y >= ymin - 1e-6 && seg.start.y <= ymax + 1e-6, "trial {trial}");
                assert!(seg.end.y >= ymin - 1e-6 && seg.end.y <= ymax + 1e-6, "trial {trial}");
            }
            (g, w) => panic!("trial {trial} mismatch got={} want={}", g.is_some(), w.is_some()),
        }
    }
}
