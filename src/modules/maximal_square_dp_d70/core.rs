use crate::types::SquareInfo;

pub fn maximal_square(matrix: &[Vec<i32>]) -> SquareInfo {
    let rows = matrix.len();
    if rows == 0 {
        return SquareInfo { side: 0, area: 0 };
    }
    let cols = matrix[0].len();
    if cols == 0 || matrix.iter().any(|row| row.len() != cols) {
        return SquareInfo { side: 0, area: 0 };
    }
    let mut dp = vec![0usize; cols + 1];
    let mut best = 0usize;
    for r in 0..rows {
        let mut prev_diag = 0usize;
        for c in 0..cols {
            let above = dp[c + 1];
            if matrix[r][c] == 1 {
                let mut value = above;
                if dp[c] < value {
                    value = dp[c];
                }
                if prev_diag < value {
                    value = prev_diag;
                }
                dp[c + 1] = value + 1;
                if dp[c + 1] > best {
                    best = dp[c + 1];
                }
            } else {
                dp[c + 1] = 0;
            }
            prev_diag = above;
        }
    }
    SquareInfo { side: best, area: best * best }
}
