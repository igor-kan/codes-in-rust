use crate::types::{ClipPoint, ClipSegment};

pub fn liang_barsky_clip(
    xmin: f64,
    ymin: f64,
    xmax: f64,
    ymax: f64,
    p0: ClipPoint,
    p1: ClipPoint,
) -> Option<ClipSegment> {
    if xmin > xmax || ymin > ymax {
        return None;
    }
    let dx = p1.x - p0.x;
    let dy = p1.y - p0.y;
    let p = [-dx, dx, -dy, dy];
    let q = [p0.x - xmin, xmax - p0.x, p0.y - ymin, ymax - p0.y];
    let mut t0 = 0.0f64;
    let mut t1 = 1.0f64;
    for i in 0..4 {
        if p[i] == 0.0 {
            if q[i] < 0.0 {
                return None;
            }
            continue;
        }
        let r = q[i] / p[i];
        if p[i] < 0.0 {
            if r > t1 {
                return None;
            }
            if r > t0 {
                t0 = r;
            }
        } else {
            if r < t0 {
                return None;
            }
            if r < t1 {
                t1 = r;
            }
        }
    }
    Some(ClipSegment {
        start: ClipPoint { x: p0.x + t0 * dx, y: p0.y + t0 * dy },
        end: ClipPoint { x: p0.x + t1 * dx, y: p0.y + t1 * dy },
    })
}
