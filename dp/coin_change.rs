//! Coin change dynamic programming: minimum coins and number of combinations.

/// Returns the minimum number of coins required to make `amount`, or `None` if impossible.
pub fn min_coins(coins: &[usize], amount: usize) -> Option<usize> {
    let inf = amount + 1;
    let mut dp = vec![inf; amount + 1];
    dp[0] = 0;
    for a in 1..=amount {
        for &c in coins {
            if c > 0 && c <= a {
                dp[a] = dp[a].min(dp[a - c] + 1);
            }
        }
    }
    (dp[amount] < inf).then_some(dp[amount])
}

/// Returns the number of distinct unordered coin combinations summing to `amount`.
pub fn count_combinations(coins: &[usize], amount: usize) -> u64 {
    let mut dp = vec![0u64; amount + 1];
    dp[0] = 1;
    for &c in coins {
        if c == 0 {
            continue;
        }
        for a in c..=amount {
            dp[a] += dp[a - c];
        }
    }
    dp[amount]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_and_combinations() {
        assert_eq!(min_coins(&[1, 3, 4], 6), Some(2));
        assert_eq!(min_coins(&[2, 5], 3), None);
        assert_eq!(count_combinations(&[1, 2, 5], 5), 4);
    }
}
