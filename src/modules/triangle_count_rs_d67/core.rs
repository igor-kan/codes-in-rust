use std::collections::HashSet;

use crate::types::{GraphEdge, TriangleReport};

pub fn count_triangles(nodes: usize, edges: &[GraphEdge]) -> TriangleReport {
    if nodes == 0 {
        return TriangleReport { total: 0, per_node: Vec::new() };
    }
    let mut degree = vec![0usize; nodes];
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for e in edges {
        if e.u >= nodes || e.v >= nodes || e.u == e.v {
            continue;
        }
        let (a, b) = if e.u < e.v { (e.u, e.v) } else { (e.v, e.u) };
        if seen.insert((a, b)) {
            degree[a] += 1;
            degree[b] += 1;
        }
    }
    let mut forward: Vec<HashSet<usize>> = vec![HashSet::new(); nodes];
    for &(a, b) in &seen {
        if degree[a] < degree[b] || (degree[a] == degree[b] && a < b) {
            forward[a].insert(b);
        } else {
            forward[b].insert(a);
        }
    }
    let mut per_node = vec![0i64; nodes];
    let mut total: i64 = 0;
    for u in 0..nodes {
        for &v in &forward[u] {
            for &w in &forward[v] {
                if forward[u].contains(&w) {
                    total += 1;
                    per_node[u] += 1;
                    per_node[v] += 1;
                    per_node[w] += 1;
                }
            }
        }
    }
    TriangleReport { total, per_node }
}
