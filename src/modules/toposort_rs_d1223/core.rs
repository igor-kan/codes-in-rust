use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn lex_topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    let mut indeg = vec![0usize; n];
    for &(u, v) in edges { adj[u].push(v); indeg[v] += 1; }
    let mut pq = BinaryHeap::new();
    for i in 0..n { if indeg[i] == 0 { pq.push(Reverse(i)); } }
    let mut out = Vec::with_capacity(n);
    while let Some(Reverse(u)) = pq.pop() {
        out.push(u);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 { pq.push(Reverse(v)); }
        }
    }
    if out.len() == n { Some(out) } else { None }
}
