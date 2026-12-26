//! Euler tour flattening of a rooted tree for O(log n) subtree sum queries.

/// Maps each vertex `v` of a rooted tree to a contiguous entry/exit interval `[tin[v], tout[v])`.
pub struct EulerTourTree {
    pub tin: Vec<usize>,
    pub tout: Vec<usize>,
    bit: Vec<i64>,
    n: usize,
}

impl EulerTourTree {
    /// Flattens `adj` rooted at `root` and initializes node values from `values`.
    pub fn new(adj: &[Vec<usize>], root: usize, values: &[i64]) -> Self {
        let n = adj.len();
        assert_eq!(values.len(), n);
        let mut tin = vec![0; n];
        let mut tout = vec![0; n];
        let mut timer = 0usize;

        // Iterative DFS to avoid stack overflow on deep trees
        let mut stack = vec![(root, usize::MAX, false)];
        while let Some((u, p, exiting)) = stack.pop() {
            if exiting {
                tout[u] = timer;
            } else {
                tin[u] = timer;
                timer += 1;
                stack.push((u, p, true));
                for &v in adj[u].iter().rev() {
                    if v != p {
                        stack.push((v, u, false));
                    }
                }
            }
        }

        let mut tree = Self {
            tin,
            tout,
            bit: vec![0; n + 1],
            n,
        };
        for (u, &val) in values.iter().enumerate() {
            tree.add_node(u, val);
        }
        tree
    }

    /// Adds `delta` to node `u`'s value in O(log n) time.
    pub fn add_node(&mut self, u: usize, delta: i64) {
        let mut i = self.tin[u] + 1;
        while i <= self.n {
            self.bit[i] += delta;
            i += i & i.wrapping_neg();
        }
    }

    fn prefix_sum(&self, mut i: usize) -> i64 {
        let mut s = 0;
        while i > 0 {
            s += self.bit[i];
            i -= i & i.wrapping_neg();
        }
        s
    }

    /// Returns the sum of values in the subtree rooted at `u` in O(log n) time.
    pub fn subtree_sum(&self, u: usize) -> i64 {
        self.prefix_sum(self.tout[u]) - self.prefix_sum(self.tin[u])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtree_queries_and_updates() {
        let mut adj = vec![vec![]; 5];
        for (u, v) in [(0, 1), (0, 2), (1, 3), (1, 4)] {
            adj[u].push(v);
            adj[v].push(u);
        }
        let values = [10, 20, 30, 40, 50];
        let mut ett = EulerTourTree::new(&adj, 0, &values);
        assert_eq!(ett.subtree_sum(0), 150);
        assert_eq!(ett.subtree_sum(1), 110);
        assert_eq!(ett.subtree_sum(2), 30);
        ett.add_node(3, 5);
        assert_eq!(ett.subtree_sum(1), 115);
        assert_eq!(ett.subtree_sum(0), 155);
    }
}
