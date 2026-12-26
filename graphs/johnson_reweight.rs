//! Johnson's algorithm for all-pairs shortest paths with negative edge weights.
//!
//! Uses Bellman-Ford vertex reweighting followed by Dijkstra from each vertex.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

const INF: i64 = i64::MAX / 4;

/// Computes the all-pairs shortest-path distance matrix for a directed graph of `n` nodes.
///
/// Returns `None` if a negative-weight cycle is detected. Unreachable pairs hold `i64::MAX / 4`.
pub fn johnson_all_pairs(n: usize, edges: &[(usize, usize, i64)]) -> Option<Vec<Vec<i64>>> {
    // Bellman-Ford from a virtual source connected to all vertices with weight 0
    let mut h = vec![0i64; n];
    for _ in 0..n {
        let mut updated = false;
        for &(u, v, w) in edges {
            if h[u] + w < h[v] {
                h[v] = h[u] + w;
                updated = true;
            }
        }
        if !updated {
            break;
        }
    }
    for &(u, v, w) in edges {
        if h[u] + w < h[v] {
            return None; // Negative cycle
        }
    }

    // Build reweighted adjacency list with non-negative weights
    let mut adj = vec![vec![]; n];
    for &(u, v, w) in edges {
        adj[u].push((v, w + h[u] - h[v]));
    }

    // Run Dijkstra from each source vertex
    let mut dist_matrix = vec![vec![INF; n]; n];
    for s in 0..n {
        let mut d = vec![INF; n];
        d[s] = 0;
        let mut pq = BinaryHeap::new();
        pq.push(Reverse((0i64, s)));
        while let Some(Reverse((du, u))) = pq.pop() {
            if du != d[u] {
                continue;
            }
            for &(v, rw) in &adj[u] {
                let cand = du + rw;
                if cand < d[v] {
                    d[v] = cand;
                    pq.push(Reverse((cand, v)));
                }
            }
        }
        for t in 0..n {
            if d[t] < INF {
                dist_matrix[s][t] = d[t] - h[s] + h[t];
            }
        }
    }
    Some(dist_matrix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_negative_edges_without_cycle() {
        let edges = vec![
            (0, 1, -5),
            (0, 2, 2),
            (1, 2, 4),
            (2, 3, 1),
            (3, 0, 3),
        ];
        let d = johnson_all_pairs(4, &edges).unwrap();
        assert_eq!(d[0], vec![0, -5, -1, 0]);
        assert_eq!(d[3], vec![3, -2, 2, 0]);
    }

    #[test]
    fn detects_negative_cycle() {
        let edges = vec![(0, 1, 1), (1, 2, -2), (2, 0, -1)];
        assert_eq!(johnson_all_pairs(3, &edges), None);
    }
}
