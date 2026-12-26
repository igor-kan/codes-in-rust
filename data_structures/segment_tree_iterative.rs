//! Bottom-up iterative segment tree over an arbitrary associative monoid.
//!
//! Supports point updates and half-open range queries `[l, r)` in O(log n)
//! time with low memory overhead and no recursion.

/// An iterative segment tree parameterized by a monoid combine function.
pub struct IterativeSegTree<T, F> {
    n: usize,
    data: Vec<T>,
    identity: T,
    combine: F,
}

impl<T: Copy, F: Fn(T, T) -> T> IterativeSegTree<T, F> {
    /// Builds an iterative segment tree from `values`.
    pub fn from_slice(values: &[T], identity: T, combine: F) -> Self {
        let n = values.len();
        let mut data = vec![identity; 2 * n];
        data[n..2 * n].copy_from_slice(values);
        for i in (1..n).rev() {
            data[i] = combine(data[2 * i], data[2 * i + 1]);
        }
        Self {
            n,
            data,
            identity,
            combine,
        }
    }

    /// Sets index `idx` to `value` in O(log n) time.
    pub fn set(&mut self, mut idx: usize, value: T) {
        assert!(idx < self.n, "index out of bounds");
        idx += self.n;
        self.data[idx] = value;
        while idx > 1 {
            idx /= 2;
            self.data[idx] = (self.combine)(self.data[2 * idx], self.data[2 * idx + 1]);
        }
    }

    /// Queries the combined monoid value over `[l, r)`.
    pub fn query(&self, mut l: usize, mut r: usize) -> T {
        assert!(l <= r && r <= self.n, "invalid range");
        l += self.n;
        r += self.n;
        let mut acc_left = self.identity;
        let mut acc_right = self.identity;
        while l < r {
            if l & 1 == 1 {
                acc_left = (self.combine)(acc_left, self.data[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                acc_right = (self.combine)(self.data[r], acc_right);
            }
            l /= 2;
            r /= 2;
        }
        (self.combine)(acc_left, acc_right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_sum_and_updates() {
        let mut st = IterativeSegTree::from_slice(&[2, 5, 1, 4, 9, 3], 0i64, |a, b| a + b);
        assert_eq!(st.query(0, 6), 24);
        assert_eq!(st.query(1, 4), 10);
        st.set(2, 10);
        assert_eq!(st.query(1, 4), 19);
        assert_eq!(st.query(3, 3), 0);
    }

    #[test]
    fn range_min_query() {
        let mut st = IterativeSegTree::from_slice(&[8, 3, 7, 1, 5, 2], i32::MAX, |a, b| a.min(b));
        assert_eq!(st.query(0, 3), 3);
        assert_eq!(st.query(2, 6), 1);
        st.set(3, 9);
        assert_eq!(st.query(2, 6), 2);
    }
}
