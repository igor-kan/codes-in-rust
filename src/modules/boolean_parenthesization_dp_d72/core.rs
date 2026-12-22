use crate::types::ParenthesizationResult;

fn apply_op(op: char, left: bool, right: bool) -> bool {
    match op {
        '&' => left && right,
        '|' => left || right,
        '^' => left ^ right,
        _ => false,
    }
}

pub fn count_parenthesizations(values: &[bool], ops: &[char]) -> ParenthesizationResult {
    let n = values.len();
    if n == 0
        || ops.len() + 1 != n
        || ops.iter().any(|&op| !matches!(op, '&' | '|' | '^'))
    {
        return ParenthesizationResult {
            true_count: 0,
            false_count: 0,
            total_count: 0,
        };
    }
    let mut true_dp = vec![vec![0u64; n]; n];
    let mut false_dp = vec![vec![0u64; n]; n];
    for i in 0..n {
        if values[i] {
            true_dp[i][i] = 1;
        } else {
            false_dp[i][i] = 1;
        }
    }
    for len in 2..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            for k in i..j {
                let op = ops[k];
                let pairs = [
                    (true, true, true_dp[i][k], true_dp[k + 1][j]),
                    (true, false, true_dp[i][k], false_dp[k + 1][j]),
                    (false, true, false_dp[i][k], true_dp[k + 1][j]),
                    (false, false, false_dp[i][k], false_dp[k + 1][j]),
                ];
                for (left, right, left_count, right_count) in pairs {
                    if left_count == 0 || right_count == 0 {
                        continue;
                    }
                    let ways = left_count.saturating_mul(right_count);
                    if apply_op(op, left, right) {
                        true_dp[i][j] = true_dp[i][j].saturating_add(ways);
                    } else {
                        false_dp[i][j] = false_dp[i][j].saturating_add(ways);
                    }
                }
            }
        }
    }
    let true_count = true_dp[0][n - 1];
    let false_count = false_dp[0][n - 1];
    let total_count = true_count.saturating_add(false_count);
    ParenthesizationResult { true_count, false_count, total_count }
}
