use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::types::{BiResult, WeightedEdge};

pub fn bidirectional_dijkstra(
    n: usize,
    edges: &[WeightedEdge],
    source: usize,
    target: usize,
) -> BiResult {
    if n == 0 || source >= n || target >= n {
        return BiResult {
            distance: None,
            settled: 0,
        };
    }
    if source == target {
        return BiResult {
            distance: Some(0),
            settled: 1,
        };
    }
    let mut forward = vec![Vec::new(); n];
    let mut backward = vec![Vec::new(); n];
    for e in edges {
        if e.from < n && e.to < n {
            forward[e.from].push((e.to, e.weight));
            backward[e.to].push((e.from, e.weight));
        }
    }
    let inf = u64::MAX;
    let mut dist_f = vec![inf; n];
    let mut dist_b = vec![inf; n];
    let mut heap_f: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    let mut heap_b: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    dist_f[source] = 0;
    dist_b[target] = 0;
    heap_f.push(Reverse((0, source)));
    heap_b.push(Reverse((0, target)));
    let mut best = inf;
    let mut settled = 0usize;
    while !heap_f.is_empty() && !heap_b.is_empty() {
        let top_f = heap_f.peek().map(|r| r.0 .0).unwrap_or(inf);
        let top_b = heap_b.peek().map(|r| r.0 .0).unwrap_or(inf);
        if top_f.saturating_add(top_b) >= best {
            break;
        }
        if top_f <= top_b {
            let Reverse((d, u)) = heap_f.pop().unwrap();
            if d != dist_f[u] {
                continue;
            }
            settled += 1;
            if dist_b[u] < inf {
                let candidate = d.saturating_add(dist_b[u]);
                if candidate < best {
                    best = candidate;
                }
            }
            if d >= best {
                continue;
            }
            for &(v, w) in &forward[u] {
                let nd = d.saturating_add(w);
                if nd < dist_f[v] {
                    dist_f[v] = nd;
                    heap_f.push(Reverse((nd, v)));
                    if dist_b[v] < inf {
                        let candidate = nd.saturating_add(dist_b[v]);
                        if candidate < best {
                            best = candidate;
                        }
                    }
                }
            }
        } else {
            let Reverse((d, u)) = heap_b.pop().unwrap();
            if d != dist_b[u] {
                continue;
            }
            settled += 1;
            if dist_f[u] < inf {
                let candidate = d.saturating_add(dist_f[u]);
                if candidate < best {
                    best = candidate;
                }
            }
            if d >= best {
                continue;
            }
            for &(v, w) in &backward[u] {
                let nd = d.saturating_add(w);
                if nd < dist_b[v] {
                    dist_b[v] = nd;
                    heap_b.push(Reverse((nd, v)));
                    if dist_f[v] < inf {
                        let candidate = nd.saturating_add(dist_f[v]);
                        if candidate < best {
                            best = candidate;
                        }
                    }
                }
            }
        }
    }
    BiResult {
        distance: if best == inf { None } else { Some(best) },
        settled,
    }
}
