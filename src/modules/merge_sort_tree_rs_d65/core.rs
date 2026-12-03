use crate::types::MergeSortTree;

impl MergeSortTree {
    pub fn new(values: &[i64]) -> Self {
        let n = values.len();
        let mut size = 1usize;
        while size < n {
            size <<= 1;
        }
        let mut tree = vec![Vec::new(); 2 * size];
        for (i, &value) in values.iter().enumerate() {
            tree[size + i] = vec![value];
        }
        for i in (1..size).rev() {
            let left = &tree[2 * i];
            let right = &tree[2 * i + 1];
            let mut merged = Vec::with_capacity(left.len() + right.len());
            let mut a = 0usize;
            let mut b = 0usize;
            while a < left.len() && b < right.len() {
                if left[a] <= right[b] {
                    merged.push(left[a]);
                    a += 1;
                } else {
                    merged.push(right[b]);
                    b += 1;
                }
            }
            while a < left.len() {
                merged.push(left[a]);
                a += 1;
            }
            while b < right.len() {
                merged.push(right[b]);
                b += 1;
            }
            tree[i] = merged;
        }
        MergeSortTree { n, size, tree }
    }

    pub fn count_le(&self, left: usize, right: usize, value: i64) -> usize {
        if self.n == 0 || left > right || right >= self.n {
            return 0;
        }
        let mut l = left + self.size;
        let mut r = right + self.size + 1;
        let mut total = 0usize;
        while l < r {
            if l & 1 == 1 {
                total += self.tree[l].partition_point(|&x| x <= value);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                total += self.tree[r].partition_point(|&x| x <= value);
            }
            l >>= 1;
            r >>= 1;
        }
        total
    }

    pub fn kth_smallest(&self, left: usize, right: usize, k: usize) -> Option<i64> {
        if self.n == 0 || left > right || right >= self.n || k == 0 || k > right - left + 1 {
            return None;
        }
        let all = &self.tree[1];
        let mut lo = 0usize;
        let mut hi = all.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.count_le(left, right, all[mid]) >= k {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        if lo < all.len() {
            Some(all[lo])
        } else {
            None
        }
    }
}
