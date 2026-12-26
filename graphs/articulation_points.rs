//! Tarjan's algorithm for finding articulation points (cut vertices).

/// Returns the sorted list of articulation points in an undirected graph.
pub fn find_articulation_points(adj: &[Vec<usize>]) -> Vec<usize> {
    struct State<'a> {
        adj: &'a [Vec<usize>],
        timer: usize,
        tin: Vec<usize>,
        low: Vec<usize>,
        visited: Vec<bool>,
        is_cut: Vec<bool>,
    }

    impl State<'_> {
        fn dfs(&mut self, v: usize, parent: Option<usize>) {
            self.visited[v] = true;
            self.tin[v] = self.timer;
            self.low[v] = self.timer;
            self.timer += 1;
            let mut children = 0usize;

            for &to in &self.adj[v] {
                if Some(to) == parent {
                    continue;
                }
                if self.visited[to] {
                    self.low[v] = self.low[v].min(self.tin[to]);
                } else {
                    self.dfs(to, Some(v));
                    self.low[v] = self.low[v].min(self.low[to]);
                    if parent.is_some() && self.low[to] >= self.tin[v] {
                        self.is_cut[v] = true;
                    }
                    children += 1;
                }
            }
            if parent.is_none() && children > 1 {
                self.is_cut[v] = true;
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
        is_cut: vec![false; n],
    };

    for v in 0..n {
        if !st.visited[v] {
            st.dfs(v, None);
        }
    }
    st.is_cut
        .into_iter()
        .enumerate()
        .filter_map(|(i, cut)| cut.then_some(i))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_cut_vertices() {
        let mut adj = vec![vec![]; 5];
        for (u, v) in [(0, 1), (1, 2), (2, 0), (1, 3), (3, 4)] {
            adj[u].push(v);
            adj[v].push(u);
        }
        assert_eq!(find_articulation_points(&adj), vec![1, 3]);
    }
}
