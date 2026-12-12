use crate::types::CoinChangeResult;

pub fn min_coins(coins: &[i32], amount: i32) -> CoinChangeResult {
    if amount < 0 {
        return CoinChangeResult { coins: 0, feasible: false };
    }
    let target = amount as usize;
    let mut dp = vec![usize::MAX; target + 1];
    dp[0] = 0;
    for value in 1..=target {
        for &coin in coins {
            if coin <= 0 {
                continue;
            }
            let step = coin as usize;
            if step > value || dp[value - step] == usize::MAX {
                continue;
            }
            let candidate = dp[value - step] + 1;
            if candidate < dp[value] {
                dp[value] = candidate;
            }
        }
    }
    if dp[target] == usize::MAX {
        CoinChangeResult { coins: 0, feasible: false }
    } else {
        CoinChangeResult { coins: dp[target], feasible: true }
    }
}
