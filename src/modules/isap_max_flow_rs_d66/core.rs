use crate::types::{FlowEdge, FlowReport};

#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    rev: usize,
    cap: i64,
}

pub fn isap_max_flow(nodes: usize, source: usize, sink: usize, edges: &[FlowEdge]) -> FlowReport {
    if nodes == 0 || source >= nodes || sink >= nodes || source == sink {
        return FlowReport { max_flow: 0 };
    }
    let mut adj: Vec<Vec<Edge>> = vec![Vec::new(); nodes];
    for e in edges {
        if e.from >= nodes || e.to >= nodes || e.from == e.to || e.cap <= 0 {
            continue;
        }
        let from = e.from;
        let to = e.to;
        let rev_target = adj[to].len();
        adj[from].push(Edge { to, rev: rev_target, cap: e.cap });
        let rev_index = adj[from].len() - 1;
        adj[to].push(Edge { to: from, rev: rev_index, cap: 0 });
    }
    let mut level = vec![nodes; nodes];
    level[sink] = 0;
    let mut queue: Vec<usize> = vec![sink];
    let mut head = 0usize;
    while head < queue.len() {
        let v = queue[head];
        head += 1;
        for idx in 0..adj[v].len() {
            let e = adj[v][idx];
            let u = e.to;
            if adj[u][e.rev].cap > 0 && level[u] == nodes {
                level[u] = level[v] + 1;
                queue.push(u);
            }
        }
    }
    if level[source] >= nodes {
        return FlowReport { max_flow: 0 };
    }
    let mut gap = vec![0usize; nodes + 2];
    for v in 0..nodes {
        if level[v] < nodes {
            gap[level[v]] += 1;
        }
    }
    let mut cur = vec![0usize; nodes];
    let mut pre = vec![usize::MAX; nodes];
    let mut pre_edge = vec![0usize; nodes];
    let mut flow = 0i64;
    let mut u = source;
    while level[source] < nodes {
        if u == sink {
            let mut aug = i64::MAX;
            let mut v = sink;
            while v != source {
                let p = pre[v];
                if p == usize::MAX {
                    break;
                }
                let cap = adj[p][pre_edge[v]].cap;
                if cap < aug {
                    aug = cap;
                }
                v = p;
            }
            if aug <= 0 {
                break;
            }
            v = sink;
            while v != source {
                let p = pre[v];
                if p == usize::MAX {
                    break;
                }
                let idx = pre_edge[v];
                let rev = adj[p][idx].rev;
                adj[p][idx].cap -= aug;
                adj[v][rev].cap += aug;
                v = p;
            }
            flow += aug;
            u = source;
            continue;
        }
        let mut advanced = false;
        while cur[u] < adj[u].len() {
            let i = cur[u];
            let e = adj[u][i];
            if e.cap > 0 && level[u] == level[e.to] + 1 {
                pre[e.to] = u;
                pre_edge[e.to] = i;
                u = e.to;
                advanced = true;
                break;
            }
            cur[u] += 1;
        }
        if advanced {
            continue;
        }
        gap[level[u]] -= 1;
        if gap[level[u]] == 0 {
            break;
        }
        let mut min_level = nodes;
        for e in &adj[u] {
            if e.cap > 0 && level[e.to] < min_level {
                min_level = level[e.to];
            }
        }
        level[u] = min_level + 1;
        gap[level[u]] += 1;
        cur[u] = 0;
        if u != source {
            u = pre[u];
            if u == usize::MAX {
                u = source;
            }
        }
    }
    FlowReport { max_flow: flow }
}
