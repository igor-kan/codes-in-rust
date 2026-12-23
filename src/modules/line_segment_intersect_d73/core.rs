use crate::types::{IntersectionReport, Point, Segment};

pub fn orientation(p: Point, q: Point, r: Point) -> i8 {
    let cross = (q.x as i128 - p.x as i128) * (r.y as i128 - p.y as i128)
        - (q.y as i128 - p.y as i128) * (r.x as i128 - p.x as i128);
    if cross > 0 {
        1
    } else if cross < 0 {
        -1
    } else {
        0
    }
}

fn on_segment(p: Point, q: Point, r: Point) -> bool {
    let min_x = q.x.min(r.x);
    let max_x = q.x.max(r.x);
    let min_y = q.y.min(r.y);
    let max_y = q.y.max(r.y);
    p.x >= min_x && p.x <= max_x && p.y >= min_y && p.y <= max_y
}

pub fn intersection_report(first: Segment, second: Segment) -> IntersectionReport {
    let a = first.start;
    let b = first.end;
    let c = second.start;
    let d = second.end;
    let o1 = orientation(a, b, c);
    let o2 = orientation(a, b, d);
    let o3 = orientation(c, d, a);
    let o4 = orientation(c, d, b);
    let mut intersects = o1 * o2 < 0 && o3 * o4 < 0;
    if !intersects && o1 == 0 && on_segment(c, a, b) {
        intersects = true;
    }
    if !intersects && o2 == 0 && on_segment(d, a, b) {
        intersects = true;
    }
    if !intersects && o3 == 0 && on_segment(a, c, d) {
        intersects = true;
    }
    if !intersects && o4 == 0 && on_segment(b, c, d) {
        intersects = true;
    }
    IntersectionReport {
        intersects,
        o1,
        o2,
        o3,
        o4,
    }
}

pub fn segments_intersect(a: Point, b: Point, c: Point, d: Point) -> bool {
    intersection_report(
        Segment { start: a, end: b },
        Segment { start: c, end: d },
    )
    .intersects
}
