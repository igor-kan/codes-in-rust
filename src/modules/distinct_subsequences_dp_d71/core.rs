use crate::types::DistinctResult;

pub fn count_distinct_subsequences(text: &str) -> DistinctResult {
    const LIMIT: i64 = 1 << 60;
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut dp = vec![0i64; n + 1];
    dp[0] = 1;
    let mut last = [-1i64; 256];
    let mut sealed = false;
    for i in 1..=n {
        let c = bytes[i - 1] as usize;
        let prev = last[c];
        let mut value = dp[i - 1] * 2;
        if prev >= 0 {
            value -= dp[prev as usize];
        }
        if value > LIMIT {
            value = LIMIT;
            sealed = true;
        }
        dp[i] = value;
        last[c] = (i - 1) as i64;
    }
    DistinctResult { count: dp[n], sealed }
}
