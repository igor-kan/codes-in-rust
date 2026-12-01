use crate::errors::ModError;

pub fn determinant(matrix: &[Vec<i64>]) -> Result<i128, ModError> {
    let n = matrix.len();
    if matrix.iter().any(|row| row.len() != n) {
        return Err(ModError::InvalidInput("matrix must be square"));
    }
    if n == 0 {
        return Ok(1);
    }
    let mut work: Vec<Vec<i128>> = matrix
        .iter()
        .map(|row| row.iter().map(|&v| v as i128).collect())
        .collect();
    let mut sign: i128 = 1;
    let mut previous: i128 = 1;
    for k in 0..n.saturating_sub(1) {
        if work[k][k] == 0 {
            let mut pivot = None;
            for r in (k + 1)..n {
                if work[r][k] != 0 {
                    pivot = Some(r);
                    break;
                }
            }
            match pivot {
                Some(r) => {
                    work.swap(k, r);
                    sign = -sign;
                }
                None => return Ok(0),
            }
        }
        let pivot_value = work[k][k];
        for i in (k + 1)..n {
            for j in (k + 1)..n {
                let numerator = work[i][j] * pivot_value - work[i][k] * work[k][j];
                work[i][j] = numerator / previous;
            }
        }
        for i in (k + 1)..n {
            work[i][k] = 0;
        }
        previous = pivot_value;
    }
    Ok(sign * work[n - 1][n - 1])
}
