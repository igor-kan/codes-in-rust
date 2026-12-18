use crate::types::MwisResult;

pub fn max_weight_independent_set(weights: &[i64], edges: &[(usize, usize)]) -> MwisResult {
    let n = weights.len();
    if n == 0 {
        return MwisResult { weight: 0, chosen: Vec::new() };
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(u, v) in edges {
        if u < n && v < n && u != v {
            adj[u].push(v);
            adj[v].push(u);
        }
    }
    let mut parent = vec![-2i32; n];
    let mut order: Vec<usize> = Vec::with_capacity(n);
    let mut roots: Vec<usize> = Vec::new();
    for start in 0..n {
        if parent[start] != -2 {
            continue;
        }
        parent[start] = -1;
        roots.push(start);
        let mut stack = vec![start];
        while let Some(u) = stack.pop() {
            order.push(u);
            for &v in &adj[u] {
                if parent[v] == -2 {
                    parent[v] = u as i32;
                    stack.push(v);
                }
            }
        }
    }
    let mut dp_exclude = vec![0i64; n];
    let mut dp_include = vec![0i64; n];
    for &u in order.iter().rev() {
        let mut include = weights[u];
        let mut exclude = 0i64;
        for &v in &adj[u] {
            if parent[v] == u as i32 {
                include += dp_exclude[v];
                let best = if dp_include[v] > dp_exclude[v] {
                    dp_include[v]
                } else {
                    dp_exclude[v]
                };
                exclude += best;
            }
        }
        dp_include[u] = include;
        dp_exclude[u] = exclude;
    }
    let mut chosen = vec![false; n];
    for &root in &roots {
        chosen[root] = dp_include[root] > dp_exclude[root];
    }
    for &u in &order {
        let p = parent[u];
        if p == -1 {
            continue;
        }
        let parent_index = p as usize;
        if chosen[parent_index] {
            chosen[u] = false;
        } else {
            chosen[u] = dp_include[u] > dp_exclude[u];
        }
    }
    let mut weight = 0i64;
    for (i, &selected) in chosen.iter().enumerate() {
        if selected {
            weight += weights[i];
        }
    }
    MwisResult { weight, chosen }
}
