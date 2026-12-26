//! Tarjan's algorithm for finding bridge (cut) edges in an undirected graph.

/// Finds all bridges in an undirected graph with `n` vertices and adjacency list `adj`.
///
/// Returned edges are normalized as `(min(u, v), max(u, v))` and sorted.
pub fn find_bridges(adj: &[Vec<usize>]) -> Vec<(usize, usize)> {
    struct State<'a> {
        adj: &'a [Vec<usize>],
        timer: usize,
        tin: Vec<usize>,
        low: Vec<usize>,
        visited: Vec<bool>,
        bridges: Vec<(usize, usize)>,
    }

    impl State<'_> {
        fn dfs(&mut self, v: usize, parent: Option<usize>) {
            self.visited[v] = true;
            self.tin[v] = self.timer;
            self.low[v] = self.timer;
            self.timer += 1;

            for &to in &self.adj[v] {
                if Some(to) == parent {
                    continue;
                }
                if self.visited[to] {
                    self.low[v] = self.low[v].min(self.tin[to]);
                } else {
                    self.dfs(to, Some(v));
                    self.low[v] = self.low[v].min(self.low[to]);
                    if self.low[to] > self.tin[v] {
                        let e = if v < to { (v, to) } else { (to, v) };
                        self.bridges.push(e);
                    }
                }
            }
        }
    }

    let n = adj.len();
    let mut st = State {
        adj,
        timer: 0,
        tin: vec![0; n],
        low: vec![0; n],
        visited: vec![false; n],
        bridges: Vec::new(),
    };

    for v in 0..n {
        if !st.visited[v] {
            st.dfs(v, None);
        }
    }
    st.bridges.sort();
    st.bridges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_bridges_between_cycles() {
        let mut adj = vec![vec![]; 6];
        let edges = [(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 5), (5, 3)];
        for (u, v) in edges {
            adj[u].push(v);
            adj[v].push(u);
        }
        assert_eq!(find_bridges(&adj), vec![(2, 3)]);
    }

    #[test]
    fn cycle_has_no_bridges() {
        let adj = vec![vec![1, 2], vec![0, 2], vec![0, 1]];
        assert!(find_bridges(&adj).is_empty());
    }
}
