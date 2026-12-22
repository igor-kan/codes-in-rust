use crate::types::TriangulationResult;

pub fn min_triangulation_cost(weights: &[i64]) -> TriangulationResult {
    let n = weights.len();
    if n < 3 {
        return TriangulationResult { cost: 0, triangles: 0 };
    }
    let mut dp = vec![vec![0i64; n]; n];
    for len in 3..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            let mut best = i64::MAX;
            for k in (i + 1)..j {
                let triangle = weights[i]
                    .saturating_mul(weights[k])
                    .saturating_mul(weights[j]);
                let candidate = dp[i][k]
                    .saturating_add(dp[k][j])
                    .saturating_add(triangle);
                if candidate < best {
                    best = candidate;
                }
            }
            dp[i][j] = best;
        }
    }
    TriangulationResult { cost: dp[0][n - 1], triangles: n - 2 }
}
