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
fn test_prop_closest_pair_divconq_rs_d64() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::types::Point;
    fn brute(points: &[Point]) -> i128 {
        let mut best = i128::MAX;
        for i in 0..points.len() {
            for j in (i + 1)..points.len() {
                let dx = points[i].x as i128 - points[j].x as i128;
                let dy = points[i].y as i128 - points[j].y as i128;
                let d = dx * dx + dy * dy;
                if d < best {
                    best = d;
                }
            }
        }
        best
    }
    let mut seed: u64 = 0x0bad_c0de_1234_5678;
    for _ in 0..16 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let count = 4 + (seed as usize % 60);
        let mut points = Vec::with_capacity(count);
        for _ in 0..count {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let x = (seed % 2001) as i64 - 1000;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let y = (seed % 2001) as i64 - 1000;
            points.push(Point { x, y });
        }
        let result = crate::core::closest_pair(&points).unwrap();
        let expected = brute(&points);
        assert_eq!(result.distance_sq, expected);
        assert_ne!(result.first, result.second);
        let dx = points[result.first].x as i128 - points[result.second].x as i128;
        let dy = points[result.first].y as i128 - points[result.second].y as i128;
        assert_eq!(dx * dx + dy * dy, result.distance_sq);
        let shifted: Vec<Point> = points.iter().map(|p| Point { x: p.x + 37, y: p.y - 11 }).collect();
        assert_eq!(crate::core::closest_pair(&shifted).unwrap().distance_sq, result.distance_sq);
    }
}
