//! Matrix chain multiplication optimal parenthesization via dynamic programming.

/// Given dimension array `dims` of length `n + 1` (matrix `i` is `dims[i] x dims[i + 1]`),
/// returns `(min_scalar_multiplications, parenthesization_string)`.
pub fn matrix_chain_order(dims: &[usize]) -> (usize, String) {
    assert!(dims.len() >= 2, "need at least one matrix");
    let n = dims.len() - 1;
    let mut cost = vec![vec![0usize; n]; n];
    let mut split = vec![vec![0usize; n]; n];

    for len in 2..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            cost[i][j] = usize::MAX;
            for k in i..j {
                let q = cost[i][k] + cost[k + 1][j] + dims[i] * dims[k + 1] * dims[j + 1];
                if q < cost[i][j] {
                    cost[i][j] = q;
                    split[i][j] = k;
                }
            }
        }
    }

    fn format(split: &[Vec<usize>], i: usize, j: usize) -> String {
        if i == j {
            format!("A{}", i + 1)
        } else {
            let k = split[i][j];
            format!("({}{})", format(split, i, k), format(split, k + 1, j))
        }
    }

    (cost[0][n - 1], format(&split, 0, n - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clrs_classic_example() {
        let dims = [30, 35, 15, 5, 10, 20, 25];
        let (min_ops, order) = matrix_chain_order(&dims);
        assert_eq!(min_ops, 15_125);
        assert_eq!(order, "((A1(A2A3))((A4A5)A6))");
    }
}
