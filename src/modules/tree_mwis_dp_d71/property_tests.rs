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
fn test_prop_tree_mwis_dp_d71() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::max_weight_independent_set;
    let brute = |weights: &[i64], edges: &[(usize, usize)]| -> i64 {
        let n = weights.len();
        let mut best = 0i64;
        for mask in 0..(1usize << n) {
            let mut ok = true;
            for &(u, v) in edges {
                if (mask >> u) & 1 == 1 && (mask >> v) & 1 == 1 {
                    ok = false;
                    break;
                }
            }
            if !ok {
                continue;
            }
            let mut total = 0i64;
            for i in 0..n {
                if (mask >> i) & 1 == 1 {
                    total += weights[i];
                }
            }
            if total > best {
                best = total;
            }
        }
        best
    };
    let mut seed: u64 = 710300;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 1 + (seed % 10) as usize;
        let mut weights = vec![0i64; n];
        for slot in weights.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = (seed % 26) as i64 - 5;
        }
        let mut edges: Vec<(usize, usize)> = Vec::with_capacity(n.saturating_sub(1));
        for i in 1..n {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let parent_index = (seed % i as u64) as usize;
            edges.push((i, parent_index));
        }
        let got = max_weight_independent_set(&weights, &edges);
        let want = brute(&weights, &edges);
        assert_eq!(got.weight, want, "trial {trial} weight");
        assert_eq!(got.chosen.len(), n, "trial {trial} chosen length");
        for &(u, v) in &edges {
            assert!(!(got.chosen[u] && got.chosen[v]), "trial {trial} adjacent selected");
        }
        let mut sum = 0i64;
        for (i, &selected) in got.chosen.iter().enumerate() {
            if selected {
                sum += weights[i];
            }
        }
        assert_eq!(sum, got.weight, "trial {trial} accounting");
        assert!(got.weight >= 0, "trial {trial} negative weight");
    }
}
