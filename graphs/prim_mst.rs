//! Prim's algorithm for Minimum Spanning Tree using a binary min-heap.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Computes the total weight of a Minimum Spanning Tree starting from `start`.
///
/// `adj[u]` contains `(v, weight)` pairs for undirected edges.
/// Returns `None` if the graph is not connected from `start`.
pub fn prim_mst(adj: &[Vec<(usize, i64)>], start: usize) -> Option<i64> {
    let n = adj.len();
    if n == 0 {
        return Some(0);
    }
    let mut visited = vec![false; n];
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0i64, start)));

    let mut total = 0i64;
    let mut count = 0usize;
    while let Some(Reverse((w, u))) = heap.pop() {
        if visited[u] {
            continue;
        }
        visited[u] = true;
        total += w;
        count += 1;
        for &(v, edge_w) in &adj[u] {
            if !visited[v] {
                heap.push(Reverse((edge_w, v)));
            }
        }
    }
    (count == n).then_some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_expected_mst_weight() {
        let mut adj = vec![vec![]; 5];
        let edges = [
            (0, 1, 2),
            (0, 3, 6),
            (1, 2, 3),
            (1, 3, 8),
            (1, 4, 5),
            (2, 4, 7),
            (3, 4, 9),
        ];
        for (u, v, w) in edges {
            adj[u].push((v, w));
            adj[v].push((u, w));
        }
        assert_eq!(prim_mst(&adj, 0), Some(16));
    }

    #[test]
    fn returns_none_for_disconnected_graph() {
        let adj = vec![vec![(1, 1)], vec![(0, 1)], vec![]];
        assert_eq!(prim_mst(&adj, 0), None);
    }
}
