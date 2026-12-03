use crate::types::{CentroidEdge, CentroidReport};

struct Solver {
    adj: Vec<Vec<usize>>,
    removed: Vec<bool>,
    size: Vec<usize>,
    limit: u64,
    parent: Vec<usize>,
    depth: Vec<usize>,
    pairs: u64,
}

impl Solver {
    fn calc_size(&mut self, u: usize, p: usize) -> usize {
        self.size[u] = 1;
        let neighbours = self.adj[u].clone();
        for v in neighbours {
            if v != p && !self.removed[v] {
                let s = self.calc_size(v, u);
                self.size[u] += s;
            }
        }
        self.size[u]
    }

    fn find_centroid(&self, u: usize, p: usize, total: usize) -> usize {
        for &v in &self.adj[u] {
            if v != p && !self.removed[v] && self.size[v] > total / 2 {
                return self.find_centroid(v, u, total);
            }
        }
        u
    }

    fn collect(&self, u: usize, p: usize, d: u64, out: &mut Vec<u64>) {
        out.push(d);
        for &v in &self.adj[u] {
            if v != p && !self.removed[v] {
                self.collect(v, u, d + 1, out);
            }
        }
    }

    fn count_pairs(distances: &mut Vec<u64>, limit: u64) -> u64 {
        distances.sort_unstable();
        let mut i = 0usize;
        let mut j = distances.len().saturating_sub(1);
        let mut total = 0u64;
        while i < j {
            if distances[i] + distances[j] <= limit {
                total += (j - i) as u64;
                i += 1;
            } else {
                if j == 0 {
                    break;
                }
                j -= 1;
            }
        }
        total
    }

    fn decompose(&mut self, u: usize, parent: usize, cdepth: usize) {
        let total = self.calc_size(u, usize::MAX);
        let centroid = self.find_centroid(u, usize::MAX, total);
        self.removed[centroid] = true;
        self.parent[centroid] = parent;
        self.depth[centroid] = cdepth;
        let mut all = Vec::new();
        self.collect(centroid, usize::MAX, 0, &mut all);
        let mut through = Self::count_pairs(&mut all, self.limit);
        let neighbours = self.adj[centroid].clone();
        for &v in &neighbours {
            if !self.removed[v] {
                let mut branch = Vec::new();
                self.collect(v, centroid, 1, &mut branch);
                through -= Self::count_pairs(&mut branch, self.limit);
            }
        }
        self.pairs += through;
        for v in neighbours {
            if !self.removed[v] {
                self.decompose(v, centroid, cdepth + 1);
            }
        }
    }
}

pub fn count_pairs_within(n: usize, edges: &[CentroidEdge], limit: usize) -> CentroidReport {
    let mut adj = vec![Vec::new(); n];
    for e in edges {
        if e.u < n && e.v < n && e.u != e.v {
            adj[e.u].push(e.v);
            adj[e.v].push(e.u);
        }
    }
    let mut solver = Solver {
        adj,
        removed: vec![false; n],
        size: vec![0; n],
        limit: limit as u64,
        parent: vec![usize::MAX; n],
        depth: vec![0; n],
        pairs: 0,
    };
    if n > 0 {
        solver.decompose(0, usize::MAX, 0);
    }
    CentroidReport {
        centroid_parent: solver.parent,
        centroid_depth: solver.depth,
        pairs_within: solver.pairs,
    }
}
