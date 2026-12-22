use crate::types::VertexCoverResult;

fn augment(
    u: usize,
    adj: &[Vec<usize>],
    seen: &mut [bool],
    pair_left: &mut [usize],
    pair_right: &mut [usize],
) -> bool {
    for &v in &adj[u] {
        if seen[v] {
            continue;
        }
        seen[v] = true;
        if pair_right[v] == usize::MAX
            || augment(pair_right[v], adj, seen, pair_left, pair_right)
        {
            pair_left[u] = v;
            pair_right[v] = u;
            return true;
        }
    }
    false
}

pub fn min_vertex_cover(
    n_left: usize,
    n_right: usize,
    edges: &[(usize, usize)],
) -> VertexCoverResult {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n_left];
    for &(u, v) in edges {
        if u < n_left && v < n_right {
            adj[u].push(v);
        }
    }
    let mut pair_left = vec![usize::MAX; n_left];
    let mut pair_right = vec![usize::MAX; n_right];
    for u in 0..n_left {
        if pair_left[u] == usize::MAX {
            let mut seen = vec![false; n_right];
            augment(u, &adj, &mut seen, &mut pair_left, &mut pair_right);
        }
    }
    let mut reach_left = vec![false; n_left];
    let mut reach_right = vec![false; n_right];
    let mut stack: Vec<usize> = Vec::new();
    for u in 0..n_left {
        if pair_left[u] == usize::MAX {
            reach_left[u] = true;
            stack.push(u);
        }
    }
    while let Some(u) = stack.pop() {
        for &v in &adj[u] {
            if pair_left[u] == v {
                continue;
            }
            if !reach_right[v] {
                reach_right[v] = true;
                let mate = pair_right[v];
                if mate != usize::MAX && !reach_left[mate] {
                    reach_left[mate] = true;
                    stack.push(mate);
                }
            }
        }
    }
    let cover_left: Vec<bool> = reach_left.iter().map(|&flag| !flag).collect();
    let cover_right = reach_right;
    let size = cover_left.iter().filter(|&&flag| flag).count()
        + cover_right.iter().filter(|&&flag| flag).count();
    VertexCoverResult { cover_left, cover_right, size }
}
