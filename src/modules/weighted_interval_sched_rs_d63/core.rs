use crate::types::{Interval, Schedule};

pub fn max_weight_schedule(intervals: &[Interval]) -> Schedule {
    let n = intervals.len();
    if n == 0 {
        return Schedule { total_weight: 0, chosen: Vec::new() };
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&idx| (intervals[idx].end, intervals[idx].start));
    let mut dp = vec![0i64; n + 1];
    let mut take = vec![false; n + 1];
    let mut compatible = vec![0usize; n + 1];
    for j in 1..=n {
        let idx = order[j - 1];
        let interval = intervals[idx];
        let predecessor = order[..j - 1]
            .partition_point(|&candidate| intervals[candidate].end <= interval.start);
        compatible[j] = predecessor;
        let with_current = dp[predecessor] + interval.weight;
        if with_current > dp[j - 1] {
            dp[j] = with_current;
            take[j] = true;
        } else {
            dp[j] = dp[j - 1];
        }
    }
    let mut chosen = Vec::new();
    let mut j = n;
    while j > 0 {
        if take[j] {
            chosen.push(order[j - 1]);
            j = compatible[j];
        } else {
            j -= 1;
        }
    }
    chosen.sort_unstable();
    Schedule { total_weight: dp[n], chosen }
}
