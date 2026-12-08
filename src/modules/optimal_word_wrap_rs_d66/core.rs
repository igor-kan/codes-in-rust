use crate::types::WrapResult;

pub fn optimal_word_wrap(lengths: &[i64], width: i64) -> WrapResult {
    let n = lengths.len();
    if n == 0 {
        return WrapResult { cost: 0, breaks: Vec::new() };
    }
    for &l in lengths {
        if l < 0 || l > width {
            return WrapResult { cost: -1, breaks: Vec::new() };
        }
    }
    let inf = 1i64 << 60;
    let mut dp = vec![inf; n + 1];
    let mut next = vec![0usize; n + 1];
    for (i, slot) in next.iter_mut().enumerate() {
        *slot = i;
    }
    dp[n] = 0;
    for i in (0..n).rev() {
        let mut line_len = 0i64;
        for j in i..n {
            if j == i {
                line_len = lengths[j];
            } else {
                line_len += 1 + lengths[j];
            }
            if line_len > width {
                break;
            }
            let mut extra = 0i64;
            if j != n - 1 {
                let slack = width - line_len;
                extra = slack * slack;
            }
            let candidate = extra + dp[j + 1];
            if candidate < dp[i] {
                dp[i] = candidate;
                next[i] = j + 1;
            }
        }
    }
    if dp[0] >= inf {
        return WrapResult { cost: -1, breaks: Vec::new() };
    }
    let mut breaks = Vec::with_capacity(n);
    let mut position = 0usize;
    while position < n {
        breaks.push(position);
        let step = next[position];
        if step <= position {
            break;
        }
        position = step;
    }
    WrapResult { cost: dp[0], breaks }
}
