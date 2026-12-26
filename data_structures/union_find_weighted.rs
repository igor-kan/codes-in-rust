//! Weighted (potential) Disjoint Set Union (Union-Find).
//!
//! Tracks relative integer differences `val[x] - val[y] = w` between elements
//! in the same connected component, supporting conflict detection.

/// Weighted Disjoint Set Union with path compression and union by rank.
pub struct WeightedDsu {
    parent: Vec<usize>,
    rank: Vec<u8>,
    /// `diff[x]` stores `weight[x] - weight[parent[x]]`.
    diff: Vec<i64>,
}

impl WeightedDsu {
    /// Creates a new structure with `n` isolated elements (`0..n`).
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
            diff: vec![0; n],
        }
    }

    /// Finds the root of `x`, compressing paths and updating relative weights.
    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] == x {
            return x;
        }
        let p = self.parent[x];
        let root = self.find(p);
        self.diff[x] += self.diff[p];
        self.parent[x] = root;
        root
    }

    /// Returns the potential of `x` relative to its component root.
    pub fn potential(&mut self, x: usize) -> i64 {
        let _ = self.find(x);
        self.diff[x]
    }

    /// Asserts `weight[x] - weight[y] == w`.
    ///
    /// Returns `Ok(true)` if a new merge occurred, `Ok(false)` if already
    /// consistent, or `Err(())` if it contradicts an existing constraint.
    pub fn union(&mut self, x: usize, y: usize, w: i64) -> Result<bool, ()> {
        let rx = self.find(x);
        let ry = self.find(y);
        if rx == ry {
            return if self.diff[x] - self.diff[y] == w {
                Ok(false)
            } else {
                Err(())
            };
        }
        if self.rank[rx] < self.rank[ry] {
            self.parent[rx] = ry;
            self.diff[rx] = w + self.diff[y] - self.diff[x];
        } else {
            self.parent[ry] = rx;
            self.diff[ry] = self.diff[x] - self.diff[y] - w;
            if self.rank[rx] == self.rank[ry] {
                self.rank[rx] += 1;
            }
        }
        Ok(true)
    }

    /// Returns `Some(weight[x] - weight[y])` if `x` and `y` are connected.
    pub fn difference(&mut self, x: usize, y: usize) -> Option<i64> {
        if self.find(x) != self.find(y) {
            None
        } else {
            Some(self.diff[x] - self.diff[y])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consistent_constraints_and_differences() {
        let mut dsu = WeightedDsu::new(5);
        assert_eq!(dsu.union(1, 0, 5), Ok(true)); // x1 - x0 = 5
        assert_eq!(dsu.union(2, 1, 3), Ok(true)); // x2 - x1 = 3
        assert_eq!(dsu.difference(2, 0), Some(8));
        assert_eq!(dsu.difference(0, 2), Some(-8));
        assert_eq!(dsu.union(2, 0, 8), Ok(false));
        assert_eq!(dsu.difference(3, 0), None);
    }

    #[test]
    fn detects_contradiction() {
        let mut dsu = WeightedDsu::new(3);
        assert_eq!(dsu.union(1, 0, 4), Ok(true));
        assert_eq!(dsu.union(2, 1, 6), Ok(true));
        assert_eq!(dsu.union(2, 0, 11), Err(()));
        assert_eq!(dsu.difference(2, 0), Some(10));
    }
}
