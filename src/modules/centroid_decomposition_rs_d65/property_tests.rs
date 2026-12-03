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
fn test_prop_centroid_decomposition_rs_d65() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::count_pairs_within;
    use crate::types::CentroidEdge;
    let brute = |n: usize, edges: &[(usize, usize)], limit: usize| -> u64 {
        let mut adj = vec![Vec::new(); n];
        for &(a, b) in edges {
            if a < n && b < n {
                adj[a].push(b);
                adj[b].push(a);
            }
        }
        let mut total = 0u64;
        for s in 0..n {
            let mut dist = vec![usize::MAX; n];
            dist[s] = 0;
            let mut queue = std::collections::VecDeque::new();
            queue.push_back(s);
            while let Some(u) = queue.pop_front() {
                for &v in &adj[u] {
                    if dist[v] == usize::MAX {
                        dist[v] = dist[u] + 1;
                        queue.push_back(v);
                    }
                }
            }
            for t in (s + 1)..n {
                if dist[t] <= limit {
                    total += 1;
                }
            }
        }
        total
    };
    let mut seed: u64 = 20260101;
    for trial in 0..40 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let n = 1 + (seed % 11) as usize;
        let mut raw = Vec::new();
        for v in 1..n {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let p = (seed % (v as u64)) as usize;
            raw.push((p, v));
        }
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let limit = (seed % 5) as usize;
        let edges: Vec<CentroidEdge> = raw
            .iter()
            .map(|&(u, v)| CentroidEdge { u, v })
            .collect();
        let report = count_pairs_within(n, &edges, limit);
        let want = brute(n, &raw, limit);
        assert_eq!(report.pairs_within, want, "trial {} n {} limit {}", trial, n, limit);
        assert_eq!(report.centroid_depth.len(), n);
        for v in 0..n {
            if report.centroid_parent[v] != usize::MAX {
                assert!(report.centroid_parent[v] < n);
                assert!(report.centroid_depth[v] >= 1);
            }
        }
    }
}
