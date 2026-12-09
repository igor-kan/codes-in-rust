use crate::types::Pt;

fn cross(origin: Pt, a: Pt, b: Pt) -> f64 {
    (a.x - origin.x) * (b.y - origin.y) - (a.y - origin.y) * (b.x - origin.x)
}

fn on_segment(a: Pt, b: Pt, p: Pt) -> bool {
    if cross(a, b, p).abs() > 1e-12 {
        return false;
    }
    let min_x = a.x.min(b.x);
    let max_x = a.x.max(b.x);
    let min_y = a.y.min(b.y);
    let max_y = a.y.max(b.y);
    p.x >= min_x - 1e-12
        && p.x <= max_x + 1e-12
        && p.y >= min_y - 1e-12
        && p.y <= max_y + 1e-12
}

pub fn point_in_polygon(polygon: &[Pt], p: Pt) -> bool {
    let n = polygon.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    for i in 0..n {
        let a = polygon[i];
        let b = polygon[(i + 1) % n];
        if on_segment(a, b, p) {
            return true;
        }
        if (a.y > p.y) != (b.y > p.y) {
            let x = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
            if x > p.x {
                inside = !inside;
            }
        }
    }
    inside
}
