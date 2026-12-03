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
fn test_prop_bidirectional_dijkstra_rs_d65() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::bidirectional_dijkstra;
    use crate::types::WeightedEdge;
    let bellman = |n: usize, edges: &[(usize, usize, u64)], s: usize, t: usize| -> Option<u64> {
        let mut dist = vec![u64::MAX; n];
        dist[s] = 0;
        for _ in 0..n {
            let mut changed = false;
            for &(u, v, w) in edges {
                if dist[u] != u64::MAX {
                    let nd = dist[u].saturating_add(w);
                    if nd < dist[v] {
                        dist[v] = nd;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        if dist[t] == u64::MAX {
            None
        } else {
            Some(dist[t])
        }
    };
    let mut seed: u64 = 27182818;
    for trial in 0..70 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let n = 2 + (seed % 6) as usize;
        let mut raw = Vec::new();
        for _ in 0..(n * 2) {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let u = (seed % (n as u64)) as usize;
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let v = (seed % (n as u64)) as usize;
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let w = 1 + (seed % 9);
            if u != v {
                raw.push((u, v, w));
            }
        }
        let edges: Vec<WeightedEdge> = raw
            .iter()
            .map(|&(from, to, weight)| WeightedEdge { from, to, weight })
            .collect();
        let got = bidirectional_dijkstra(n, &edges, 0, n - 1).distance;
        let want = bellman(n, &raw, 0, n - 1);
        assert_eq!(got, want, "trial {} n {}", trial, n);
    }
}
