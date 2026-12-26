//! Monotonic deque for O(n) sliding-window minimum and maximum queries.

use std::collections::VecDeque;

/// Returns the minimum value in every contiguous window of length `k`.
///
/// Returns an empty vector if `k == 0` or `k > values.len()`.
pub fn sliding_window_min(values: &[i64], k: usize) -> Vec<i64> {
    if k == 0 || k > values.len() {
        return Vec::new();
    }
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::with_capacity(values.len() - k + 1);
    for (i, &v) in values.iter().enumerate() {
        while dq.back().is_some_and(|&idx| values[idx] >= v) {
            dq.pop_back();
        }
        dq.push_back(i);
        if dq.front().is_some_and(|&idx| idx + k <= i) {
            dq.pop_front();
        }
        if i + 1 >= k {
            out.push(values[*dq.front().unwrap()]);
        }
    }
    out
}

/// Returns the maximum value in every contiguous window of length `k`.
///
/// Returns an empty vector if `k == 0` or `k > values.len()`.
pub fn sliding_window_max(values: &[i64], k: usize) -> Vec<i64> {
    if k == 0 || k > values.len() {
        return Vec::new();
    }
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::with_capacity(values.len() - k + 1);
    for (i, &v) in values.iter().enumerate() {
        while dq.back().is_some_and(|&idx| values[idx] <= v) {
            dq.pop_back();
        }
        dq.push_back(i);
        if dq.front().is_some_and(|&idx| idx + k <= i) {
            dq.pop_front();
        }
        if i + 1 >= k {
            out.push(values[*dq.front().unwrap()]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sliding_min_and_max() {
        let data = [1, 3, -1, -3, 5, 3, 6, 7];
        assert_eq!(sliding_window_min(&data, 3), vec![-1, -3, -3, -3, 3, 3]);
        assert_eq!(sliding_window_max(&data, 3), vec![3, 3, 5, 5, 6, 7]);
        assert_eq!(sliding_window_min(&data, 0), Vec::<i64>::new());
        assert_eq!(sliding_window_max(&data, 99), Vec::<i64>::new());
    }
}
