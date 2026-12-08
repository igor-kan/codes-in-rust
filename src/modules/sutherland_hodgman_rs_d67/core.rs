use crate::types::{PolyPoint, PolyResult};

fn intersection(p: PolyPoint, q: PolyPoint, a: f64, b: f64, c: f64) -> PolyPoint {
    let denom = a * (q.x - p.x) + b * (q.y - p.y);
    if denom == 0.0 {
        return p;
    }
    let t = (c - (a * p.x + b * p.y)) / denom;
    PolyPoint { x: p.x + t * (q.x - p.x), y: p.y + t * (q.y - p.y) }
}

fn clip_against(poly: &[PolyPoint], a: f64, b: f64, c: f64) -> Vec<PolyPoint> {
    if poly.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(poly.len() + 4);
    let mut prev = poly[poly.len() - 1];
    let mut prev_inside = a * prev.x + b * prev.y <= c;
    for &cur in poly {
        let cur_inside = a * cur.x + b * cur.y <= c;
        if cur_inside {
            if !prev_inside {
                out.push(intersection(prev, cur, a, b, c));
            }
            out.push(cur);
        } else if prev_inside {
            out.push(intersection(prev, cur, a, b, c));
        }
        prev = cur;
        prev_inside = cur_inside;
    }
    out
}

pub fn clip_polygon(
    polygon: &[PolyPoint],
    xmin: f64,
    ymin: f64,
    xmax: f64,
    ymax: f64,
) -> PolyResult {
    if polygon.is_empty() || xmin > xmax || ymin > ymax {
        return PolyResult { vertices: Vec::new(), inside: false };
    }
    let mut current = polygon.to_vec();
    let planes = [
        (-1.0, 0.0, -xmin),
        (1.0, 0.0, xmax),
        (0.0, -1.0, -ymin),
        (0.0, 1.0, ymax),
    ];
    for &(a, b, c) in &planes {
        current = clip_against(&current, a, b, c);
        if current.is_empty() {
            return PolyResult { vertices: Vec::new(), inside: false };
        }
    }
    PolyResult { vertices: current, inside: true }
}
