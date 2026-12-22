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
fn test_prop_polygon_triangulation_dp_d72() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::min_triangulation_cost;
    let mut seed: u64 = 720400;
    for trial in 0..150 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 3 + (seed % 7) as usize;
        let mut weights = vec![0i64; n];
        for slot in weights.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = 1 + (seed % 6) as i64;
        }
        let got = min_triangulation_cost(&weights);
        assert_eq!(got.triangles, n - 2, "trial {trial} triangle count");
        let mut fan = 0i64;
        for k in 1..(n - 1) {
            fan += weights[0] * weights[k] * weights[k + 1];
        }
        assert!(got.cost <= fan, "trial {trial} fan upper bound");
        assert!(got.cost > 0, "trial {trial} positive cost");
        let scaled: Vec<i64> = weights.iter().map(|&w| w * 2).collect();
        let scaled_got = min_triangulation_cost(&scaled);
        assert_eq!(scaled_got.cost, got.cost * 8, "trial {trial} cubic scaling");
        let equal = vec![3i64; n];
        let equal_got = min_triangulation_cost(&equal);
        assert_eq!(
            equal_got.cost,
            ((n - 2) as i64) * 27,
            "trial {trial} equal weights"
        );
        let again = min_triangulation_cost(&weights);
        assert_eq!(again, got, "trial {trial} deterministic");
    }
}
