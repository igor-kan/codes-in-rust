use crate::types::MatrixRect;

fn empty_rect() -> MatrixRect {
    MatrixRect { top: 0, left: 0, bottom: 0, right: 0, sum: 0 }
}

pub fn max_sum_subrectangle(matrix: &[Vec<i64>]) -> MatrixRect {
    if matrix.is_empty() {
        return empty_rect();
    }
    let cols = matrix[0].len();
    if cols == 0 {
        return empty_rect();
    }
    if matrix.iter().any(|row| row.len() != cols) {
        return empty_rect();
    }
    let rows = matrix.len();
    let mut best = i64::MIN / 4;
    let mut rect = empty_rect();
    for top in 0..rows {
        let mut band = vec![0i64; cols];
        for bottom in top..rows {
            for c in 0..cols {
                band[c] += matrix[bottom][c];
            }
            let mut cur_sum = 0i64;
            let mut cur_left = 0usize;
            for c in 0..cols {
                if cur_sum <= 0 {
                    cur_sum = band[c];
                    cur_left = c;
                } else {
                    cur_sum += band[c];
                }
                if cur_sum > best {
                    best = cur_sum;
                    rect = MatrixRect { top, left: cur_left, bottom, right: c, sum: cur_sum };
                }
            }
        }
    }
    rect
}
