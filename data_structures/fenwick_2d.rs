//! 2D Fenwick Tree (Binary Indexed Tree) for submatrix sum queries.
//!
//! Supports point additions and rectangular prefix/range sum queries
//! in O(log R * log C) time using 0-based public indexing.

/// A 2D Binary Indexed Tree storing `i64` values.
pub struct Fenwick2D {
    rows: usize,
    cols: usize,
    tree: Vec<i64>,
}

impl Fenwick2D {
    /// Creates an all-zero `rows x cols` 2D Fenwick tree.
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            tree: vec![0; (rows + 1) * (cols + 1)],
        }
    }

    /// Adds `delta` to cell `(r, c)` (0-indexed).
    pub fn add(&mut self, r: usize, c: usize, delta: i64) {
        assert!(r < self.rows && c < self.cols, "index out of bounds");
        let stride = self.cols + 1;
        let mut i = r + 1;
        while i <= self.rows {
            let mut j = c + 1;
            while j <= self.cols {
                self.tree[i * stride + j] += delta;
                j += j & j.wrapping_neg();
            }
            i += i & i.wrapping_neg();
        }
    }

    /// Returns the sum of the rectangle `[0..=r, 0..=c]` (0-indexed).
    pub fn prefix_sum(&self, r: usize, c: usize) -> i64 {
        assert!(r < self.rows && c < self.cols, "index out of bounds");
        let stride = self.cols + 1;
        let mut sum = 0i64;
        let mut i = r + 1;
        while i > 0 {
            let mut j = c + 1;
            while j > 0 {
                sum += self.tree[i * stride + j];
                j -= j & j.wrapping_neg();
            }
            i -= i & i.wrapping_neg();
        }
        sum
    }

    /// Returns the sum over the inclusive rectangle `[r1..=r2, c1..=c2]`.
    pub fn range_sum(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> i64 {
        assert!(r1 <= r2 && c1 <= c2, "invalid range");
        let mut res = self.prefix_sum(r2, c2);
        if r1 > 0 {
            res -= self.prefix_sum(r1 - 1, c2);
        }
        if c1 > 0 {
            res -= self.prefix_sum(r2, c1 - 1);
        }
        if r1 > 0 && c1 > 0 {
            res += self.prefix_sum(r1 - 1, c1 - 1);
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_naive_2d_sums() {
        let mut ft = Fenwick2D::new(4, 5);
        let mut grid = [[0i64; 5]; 4];
        let updates = [(0, 0, 3), (1, 2, 7), (3, 4, -2), (2, 1, 5), (1, 2, 4)];
        for (r, c, v) in updates {
            ft.add(r, c, v);
            grid[r][c] += v;
        }
        for r1 in 0..4 {
            for r2 in r1..4 {
                for c1 in 0..5 {
                    for c2 in c1..5 {
                        let mut expected = 0;
                        for row in &grid[r1..=r2] {
                            for &cell in &row[c1..=c2] {
                                expected += cell;
                            }
                        }
                        assert_eq!(ft.range_sum(r1, c1, r2, c2), expected);
                    }
                }
            }
        }
    }
}
