//! 2D line segment intersection, orientation test, and closest point projection.

/// A 2D Cartesian point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

const EPS: f64 = 1e-12;

/// Signed cross product `(b - a) x (c - a)`.
pub fn orientation(a: Point, b: Point, c: Point) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// Returns `true` if `p` lies on the axis-aligned bounding box of `(a, b)`.
pub fn on_segment(a: Point, b: Point, p: Point) -> bool {
    p.x >= a.x.min(b.x) - EPS
        && p.x <= a.x.max(b.x) + EPS
        && p.y >= a.y.min(b.y) - EPS
        && p.y <= a.y.max(b.y) + EPS
}

/// Returns `true` if closed segments `(a, b)` and `(c, d)` intersect.
pub fn segments_intersect(a: Point, b: Point, c: Point, d: Point) -> bool {
    let o1 = orientation(a, b, c);
    let o2 = orientation(a, b, d);
    let o3 = orientation(c, d, a);
    let o4 = orientation(c, d, b);

    if (o1 > EPS && o2 < -EPS || o1 < -EPS && o2 > EPS)
        && (o3 > EPS && o4 < -EPS || o3 < -EPS && o4 > EPS)
    {
        return true;
    }
    if o1.abs() <= EPS && on_segment(a, b, c) {
        return true;
    }
    if o2.abs() <= EPS && on_segment(a, b, d) {
        return true;
    }
    if o3.abs() <= EPS && on_segment(c, d, a) {
        return true;
    }
    if o4.abs() <= EPS && on_segment(c, d, b) {
        return true;
    }
    false
}

/// Returns the closest point on closed segment `(a, b)` to `p`.
pub fn closest_point_on_segment(a: Point, b: Point, p: Point) -> Point {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len_sq = dx * dx + dy * dy;
    if len_sq <= EPS {
        return a;
    }
    let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / len_sq).clamp(0.0, 1.0);
    Point {
        x: a.x + t * dx,
        y: a.y + t * dy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_and_disjoint_segments() {
        let p00 = Point { x: 0.0, y: 0.0 };
        let p11 = Point { x: 1.0, y: 1.0 };
        let p01 = Point { x: 0.0, y: 1.0 };
        let p10 = Point { x: 1.0, y: 0.0 };
        assert!(segments_intersect(p00, p11, p01, p10));

        let q1 = Point { x: 2.0, y: 0.0 };
        let q2 = Point { x: 3.0, y: 0.0 };
        assert!(!segments_intersect(p00, p11, q1, q2));
    }

    #[test]
    fn projection_clamps_to_segment() {
        let a = Point { x: 0.0, y: 0.0 };
        let b = Point { x: 4.0, y: 0.0 };
        let mid = closest_point_on_segment(a, b, Point { x: 1.5, y: 3.0 });
        assert!((mid.x - 1.5).abs() < 1e-12 && mid.y.abs() < 1e-12);
        let clamped = closest_point_on_segment(a, b, Point { x: 10.0, y: 2.0 });
        assert_eq!(clamped, b);
    }
}
