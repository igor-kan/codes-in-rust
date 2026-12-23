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
fn test_unit_line_segment_intersect_d73() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::{intersection_report, orientation, segments_intersect};
use crate::types::{Point, Segment};
let p = |x: i64, y: i64| Point { x, y };
assert_eq!(orientation(p(0, 0), p(1, 0), p(0, 1)), 1);
assert_eq!(orientation(p(0, 0), p(1, 0), p(0, -1)), -1);
assert_eq!(orientation(p(0, 0), p(2, 2), p(1, 1)), 0);
assert!(segments_intersect(p(0, 0), p(2, 2), p(0, 2), p(2, 0)));
assert!(!segments_intersect(p(0, 0), p(1, 1), p(2, 2), p(3, 3)));
assert!(segments_intersect(p(0, 0), p(3, 0), p(2, 0), p(5, 0)));
assert!(segments_intersect(p(0, 0), p(2, 2), p(2, 2), p(4, 0)));
assert!(segments_intersect(p(0, 0), p(4, 0), p(2, 0), p(2, 3)));
assert!(!segments_intersect(p(0, 0), p(2, 0), p(0, 1), p(2, 1)));
assert!(segments_intersect(p(1, 1), p(1, 1), p(0, 0), p(2, 2)));
assert!(!segments_intersect(p(3, 3), p(3, 3), p(0, 0), p(2, 2)));
assert!(segments_intersect(p(1, 5), p(1, -3), p(0, 0), p(4, 1)));
assert!(!segments_intersect(p(0, 0), p(0, 3), p(1, 0), p(1, 3)));
let report = intersection_report(
    Segment { start: p(0, 0), end: p(2, 2) },
    Segment { start: p(0, 2), end: p(2, 0) },
);
assert!(report.intersects);
assert_eq!(report.o1, 1);
assert_eq!(report.o2, -1);
assert_eq!(report.o3, -1);
assert_eq!(report.o4, 1);
let collinear_report = intersection_report(
    Segment { start: p(0, 0), end: p(2, 0) },
    Segment { start: p(3, 0), end: p(5, 0) },
);
assert!(!collinear_report.intersects);
assert_eq!(collinear_report.o1, 0);
assert_eq!(collinear_report.o2, 0);
assert_eq!(collinear_report.o3, 0);
assert_eq!(collinear_report.o4, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
