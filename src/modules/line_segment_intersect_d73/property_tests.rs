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
fn test_prop_line_segment_intersect_d73() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::{intersection_report, orientation, segments_intersect};
use crate::types::{Point, Segment};
let mut seed: u64 = 730500;
for trial in 0..400 {
    let mut next_point = || -> Point {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = (seed % 7) as i64 - 3;
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let y = (seed % 7) as i64 - 3;
        Point { x, y }
    };
    let a = next_point();
    let b = next_point();
    let c = next_point();
    let d = next_point();
    let hit = segments_intersect(a, b, c, d);
    assert_eq!(hit, segments_intersect(c, d, a, b), "trial {trial} swap");
    assert_eq!(hit, segments_intersect(b, a, d, c), "trial {trial} reverse both");
    assert_eq!(hit, segments_intersect(b, a, c, d), "trial {trial} reverse first");
    let report = intersection_report(
        Segment { start: a, end: b },
        Segment { start: c, end: d },
    );
    assert_eq!(report.intersects, hit);
    assert_eq!(report.o1, orientation(a, b, c));
    assert_eq!(report.o2, orientation(a, b, d));
    assert_eq!(report.o3, orientation(c, d, a));
    assert_eq!(report.o4, orientation(c, d, b));
    if hit {
        let overlap_x = a.x.min(b.x).max(c.x.min(d.x)) <= a.x.max(b.x).min(c.x.max(d.x));
        let overlap_y = a.y.min(b.y).max(c.y.min(d.y)) <= a.y.max(b.y).min(c.y.max(d.y));
        assert!(overlap_x && overlap_y, "trial {trial} bounding boxes");
    }
    if a == c || a == d || b == c || b == d {
        assert!(hit, "trial {trial} shared endpoint");
    }
    assert_eq!(hit, segments_intersect(a, b, c, d));
    assert_eq!(report, intersection_report(
        Segment { start: a, end: b },
        Segment { start: c, end: d },
    ));
}
}
