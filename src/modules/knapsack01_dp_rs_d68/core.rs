use crate::types::KnapsackPlan;

pub fn solve_knapsack(weights: &[usize], values: &[i64], capacity: usize) -> KnapsackPlan {
    let n = weights.len().min(values.len());
    let mut dp = vec![vec![0i64; capacity + 1]; n + 1];
    for i in 1..=n {
        let w = weights[i - 1];
        let v = values[i - 1];
        for c in 0..=capacity {
            dp[i][c] = dp[i - 1][c];
            if w <= c {
                let candidate = dp[i - 1][c - w] + v;
                if candidate > dp[i][c] {
                    dp[i][c] = candidate;
                }
            }
        }
    }
    let mut chosen: Vec<usize> = Vec::new();
    let mut remaining = capacity;
    let mut total_weight = 0usize;
    for i in (1..=n).rev() {
        if dp[i][remaining] != dp[i - 1][remaining] {
            chosen.push(i - 1);
            remaining -= weights[i - 1];
            total_weight += weights[i - 1];
        }
    }
    chosen.reverse();
    KnapsackPlan { value: dp[n][capacity], weight: total_weight as i64, chosen }
}
