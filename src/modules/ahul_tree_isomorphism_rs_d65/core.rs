use crate::types::{IsoReport, TreeEdge};

fn build_adj(n: usize, edges: &[TreeEdge]) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for e in edges {
        if e.u < n && e.v < n && e.u != e.v {
            adj[e.u].push(e.v);
            adj[e.v].push(e.u);
        }
    }
    adj
}

fn centers(adj: &[Vec<usize>]) -> Vec<usize> {
    let n = adj.len();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![0];
    }
    let mut deg = vec![0usize; n];
    for (u, neighbours) in adj.iter().enumerate() {
        deg[u] = neighbours.len();
    }
    let mut leaves: Vec<usize> = (0..n).filter(|&i| deg[i] <= 1).collect();
    let mut remaining = n;
    while remaining > 2 {
        remaining -= leaves.len();
        let mut next = Vec::new();
        for &leaf in &leaves {
            deg[leaf] = 0;
            for &v in &adj[leaf] {
                if deg[v] > 0 {
                    deg[v] -= 1;
                    if deg[v] == 1 {
                        next.push(v);
                    }
                }
            }
        }
        leaves = next;
    }
    leaves
}

fn encode(adj: &[Vec<usize>], u: usize, parent: usize) -> String {
    let mut kids: Vec<String> = adj[u]
        .iter()
        .filter(|&&v| v != parent)
        .map(|&v| encode(adj, v, u))
        .collect();
    kids.sort();
    let mut out = String::new();
    out.push('(');
    for kid in kids {
        out.push_str(&kid);
    }
    out.push(')');
    out
}

pub fn rooted_canonical(n: usize, edges: &[TreeEdge], root: usize) -> String {
    if root >= n {
        return String::new();
    }
    let adj = build_adj(n, edges);
    encode(&adj, root, usize::MAX)
}

pub fn classify_tree(n: usize, edges: &[TreeEdge]) -> (String, usize) {
    let adj = build_adj(n, edges);
    let cs = centers(&adj);
    let mut best: Option<String> = None;
    for &c in &cs {
        let candidate = encode(&adj, c, usize::MAX);
        match &best {
            Some(current) => {
                if candidate < *current {
                    best = Some(candidate);
                }
            }
            None => best = Some(candidate),
        }
    }
    (best.unwrap_or_default(), cs.len())
}

pub fn trees_isomorphic(
    a_n: usize,
    a_edges: &[TreeEdge],
    b_n: usize,
    b_edges: &[TreeEdge],
) -> IsoReport {
    let (canon_a, centers_a) = classify_tree(a_n, a_edges);
    let (canon_b, _) = classify_tree(b_n, b_edges);
    IsoReport {
        isomorphic: canon_a == canon_b,
        canonical_a: canon_a,
        canonical_b: canon_b,
        center_count: centers_a,
    }
}
