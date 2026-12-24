pub fn knapsack_01(capacity: usize, items: &[(usize, i64)]) -> i64 {
    let mut dp = vec![0i64; capacity + 1];
    for &(w, v) in items {
        if w > capacity { continue; }
        for c in (w..=capacity).rev() {
            dp[c] = dp[c].max(dp[c - w] + v);
        }
    }
    dp[capacity]
}
