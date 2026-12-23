pub struct TreeLca {
    logk: usize,
    dep: Vec<usize>,
    dist: Vec<i64>,
    up: Vec<Vec<usize>>,
}

impl TreeLca {
    pub fn new(n: usize, edges: &[(usize, usize, i64)]) -> Self {
        let mut logk = 1;
        while (1 << logk) <= n { logk += 1; }
        let mut adj = vec![Vec::new(); n];
        for &(u, v, w) in edges { adj[u].push((v, w)); adj[v].push((u, w)); }
        let mut dep = vec![0; n];
        let mut dist = vec![0i64; n];
        let mut up = vec![vec![0; n]; logk];
        let mut st = vec![(0usize, 0usize)];
        while let Some((u, p)) = st.pop() {
            up[0][u] = p;
            for k in 1..logk { up[k][u] = up[k - 1][up[k - 1][u]]; }
            for &(v, w) in &adj[u] {
                if v != p { dep[v] = dep[u] + 1; dist[v] = dist[u] + w; st.push((v, u)); }
            }
        }
        Self { logk, dep, dist, up }
    }
    pub fn lca(&self, mut u: usize, mut v: usize) -> usize {
        if self.dep[u] < self.dep[v] { std::mem::swap(&mut u, &mut v); }
        let diff = self.dep[u] - self.dep[v];
        for k in 0..self.logk { if ((diff >> k) & 1) == 1 { u = self.up[k][u]; } }
        if u == v { return u; }
        for k in (0..self.logk).rev() {
            if self.up[k][u] != self.up[k][v] { u = self.up[k][u]; v = self.up[k][v]; }
        }
        self.up[0][u]
    }
    pub fn path_dist(&self, u: usize, v: usize) -> i64 {
        let w = self.lca(u, v);
        self.dist[u] + self.dist[v] - 2 * self.dist[w]
    }
}
