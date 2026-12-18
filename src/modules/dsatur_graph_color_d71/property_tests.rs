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
fn test_prop_dsatur_graph_color_d71() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::dsatur_color;
    let mut seed: u64 = 710400;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = (seed % 13) as usize;
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for i in 0..n {
            for j in (i + 1)..n {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                if seed % 100 < 35 {
                    edges.push((i, j));
                }
            }
        }
        let got = dsatur_color(n, &edges);
        assert_eq!(got.colors.len(), n, "trial {trial} colors length");
        if n == 0 {
            assert_eq!(got.color_count, 0, "trial {trial} empty count");
            continue;
        }
        assert!(got.color_count >= 1 && got.color_count <= n, "trial {trial} color bound");
        let mut used = vec![false; got.color_count];
        for &c in &got.colors {
            assert!(c < got.color_count, "trial {trial} color range");
            used[c] = true;
        }
        assert!(used.iter().all(|&flag| flag), "trial {trial} unused color");
        for &(u, v) in &edges {
            assert_ne!(got.colors[u], got.colors[v], "trial {trial} invalid edge");
        }
        let mut degrees = vec![0usize; n];
        for &(u, v) in &edges {
            degrees[u] += 1;
            degrees[v] += 1;
        }
        let max_degree = degrees.iter().copied().max().unwrap_or(0);
        assert!(got.color_count <= max_degree + 1, "trial {trial} degree bound");
        if edges.is_empty() {
            assert_eq!(got.color_count, 1, "trial {trial} edgeless count");
        }
        let again = dsatur_color(n, &edges);
        assert_eq!(again, got, "trial {trial} nondeterministic");
    }
}
