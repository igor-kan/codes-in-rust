use std::collections::VecDeque;

use crate::types::{FlowEdge, FlowNetwork};

impl FlowNetwork {
    pub fn new(n: usize) -> Self {
        Self {
            n,
            adj: vec![Vec::new(); n],
        }
    }

    pub fn add_edge(&mut self, u: usize, v: usize, cap: i64) {
        if u >= self.n || v >= self.n || u == v {
            return;
        }
        let forward = FlowEdge {
            to: v,
            rev: self.adj[v].len(),
            cap,
        };
        let backward = FlowEdge {
            to: u,
            rev: self.adj[u].len(),
            cap: 0,
        };
        self.adj[u].push(forward);
        self.adj[v].push(backward);
    }

    pub fn max_flow(&mut self, s: usize, t: usize) -> i64 {
        if self.n == 0 || s >= self.n || t >= self.n || s == t {
            return 0;
        }
        let n = self.n;
        let mut height = vec![0i64; n];
        let mut excess = vec![0i64; n];
        height[s] = n as i64;
        for i in 0..self.adj[s].len() {
            let (to, rev, cap) = {
                let e = &self.adj[s][i];
                (e.to, e.rev, e.cap)
            };
            if cap <= 0 {
                continue;
            }
            self.adj[s][i].cap = 0;
            self.adj[to][rev].cap += cap;
            excess[to] += cap;
            excess[s] -= cap;
        }
        let mut active: VecDeque<usize> = VecDeque::new();
        let mut queued = vec![false; n];
        for v in 0..n {
            if v != s && v != t && excess[v] > 0 {
                active.push_back(v);
                queued[v] = true;
            }
        }
        while let Some(u) = active.pop_front() {
            queued[u] = false;
            self.discharge(u, s, t, &mut height, &mut excess, &mut active, &mut queued);
        }
        excess[t]
    }

    fn discharge(
        &mut self,
        u: usize,
        s: usize,
        t: usize,
        height: &mut [i64],
        excess: &mut [i64],
        active: &mut VecDeque<usize>,
        queued: &mut [bool],
    ) {
        while excess[u] > 0 {
            let mut pushed = false;
            for i in 0..self.adj[u].len() {
                let (v, rev, cap) = {
                    let e = &self.adj[u][i];
                    (e.to, e.rev, e.cap)
                };
                if cap <= 0 || height[u] != height[v] + 1 {
                    continue;
                }
                let delta = excess[u].min(cap);
                self.adj[u][i].cap -= delta;
                self.adj[v][rev].cap += delta;
                excess[u] -= delta;
                excess[v] += delta;
                if v != s && v != t && excess[v] > 0 && !queued[v] {
                    active.push_back(v);
                    queued[v] = true;
                }
                pushed = true;
                if excess[u] == 0 {
                    break;
                }
            }
            if pushed {
                continue;
            }
            let mut best = i64::MAX;
            for e in &self.adj[u] {
                if e.cap > 0 && height[e.to] < best {
                    best = height[e.to];
                }
            }
            if best == i64::MAX {
                break;
            }
            height[u] = best + 1;
            let _ = t;
        }
    }
}
