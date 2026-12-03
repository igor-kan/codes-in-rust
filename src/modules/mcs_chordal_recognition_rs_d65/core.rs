use crate::types::{ChordalEdge, ChordalReport};

pub fn maximum_cardinality_search(n: usize, edges: &[ChordalEdge]) -> ChordalReport {
    if n == 0 {
        return ChordalReport {
            order: Vec::new(),
            is_chordal: true,
            max_clique: 0,
        };
    }
    let mut adj = vec![Vec::new(); n];
    let mut matrix = vec![vec![false; n]; n];
    for e in edges {
        if e.u < n && e.v < n && e.u != e.v {
            adj[e.u].push(e.v);
            adj[e.v].push(e.u);
            matrix[e.u][e.v] = true;
            matrix[e.v][e.u] = true;
        }
    }
    let mut weight = vec![0usize; n];
    let mut used = vec![false; n];
    let mut order = Vec::with_capacity(n);
    for _ in 0..n {
        let mut pick = usize::MAX;
        for v in 0..n {
            if used[v] {
                continue;
            }
            if pick == usize::MAX || weight[v] > weight[pick] {
                pick = v;
            }
        }
        used[pick] = true;
        order.push(pick);
        for &u in &adj[pick] {
            if !used[u] {
                weight[u] += 1;
            }
        }
    }
    let mut pos = vec![0usize; n];
    for (i, &v) in order.iter().enumerate() {
        pos[v] = i;
    }
    let mut chordal = true;
    let mut max_clique = 0usize;
    for &v in order.iter().rev() {
        let later: Vec<usize> = adj[v]
            .iter()
            .copied()
            .filter(|&u| pos[u] < pos[v])
            .collect();
        for i in 0..later.len() {
            for j in (i + 1)..later.len() {
                if !matrix[later[i]][later[j]] {
                    chordal = false;
                }
            }
        }
        if later.len() + 1 > max_clique {
            max_clique = later.len() + 1;
        }
    }
    if !chordal {
        max_clique = 0;
    }
    ChordalReport {
        order,
        is_chordal: chordal,
        max_clique,
    }
}
