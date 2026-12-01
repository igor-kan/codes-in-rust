use crate::errors::ModError;
use crate::types::{ClosestPair, Point};

fn squared(a: Point, b: Point) -> i128 {
    let dx = a.x as i128 - b.x as i128;
    let dy = a.y as i128 - b.y as i128;
    dx * dx + dy * dy
}

fn solve(points: &[Point], order: &[usize]) -> (i128, usize, usize, Vec<usize>) {
    let n = order.len();
    if n <= 3 {
        let mut best = i128::MAX;
        let mut first = order[0];
        let mut second = order[1];
        for a in 0..n {
            for b in (a + 1)..n {
                let distance = squared(points[order[a]], points[order[b]]);
                if distance < best {
                    best = distance;
                    first = order[a];
                    second = order[b];
                }
            }
        }
        let mut by_y = order.to_vec();
        by_y.sort_by_key(|&p| (points[p].y, points[p].x));
        return (best, first, second, by_y);
    }
    let mid = n / 2;
    let mid_x = points[order[mid]].x;
    let (left_distance, left_first, left_second, left_y) = solve(points, &order[..mid]);
    let (right_distance, right_first, right_second, right_y) = solve(points, &order[mid..]);
    let (mut best, mut first, mut second) = if left_distance <= right_distance {
        (left_distance, left_first, left_second)
    } else {
        (right_distance, right_first, right_second)
    };
    let mut merged = Vec::with_capacity(n);
    let mut a = 0usize;
    let mut b = 0usize;
    while a < left_y.len() && b < right_y.len() {
        if (points[left_y[a]].y, points[left_y[a]].x) <= (points[right_y[b]].y, points[right_y[b]].x) {
            merged.push(left_y[a]);
            a += 1;
        } else {
            merged.push(right_y[b]);
            b += 1;
        }
    }
    merged.extend_from_slice(&left_y[a..]);
    merged.extend_from_slice(&right_y[b..]);
    let mut strip = Vec::new();
    for &p in &merged {
        let dx = points[p].x as i128 - mid_x as i128;
        if dx * dx < best {
            strip.push(p);
        }
    }
    for i in 0..strip.len() {
        for j in (i + 1)..strip.len() {
            let dy = points[strip[j]].y as i128 - points[strip[i]].y as i128;
            if dy * dy >= best {
                break;
            }
            let distance = squared(points[strip[i]], points[strip[j]]);
            if distance < best {
                best = distance;
                first = strip[i];
                second = strip[j];
            }
        }
    }
    (best, first, second, merged)
}

pub fn closest_pair(points: &[Point]) -> Result<ClosestPair, ModError> {
    if points.len() < 2 {
        return Err(ModError::EmptyInput);
    }
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|&a, &b| (points[a].x, points[a].y).cmp(&(points[b].x, points[b].y)));
    let (distance_sq, first, second, _) = solve(points, &order);
    Ok(ClosestPair { distance_sq, first, second })
}
