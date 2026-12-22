use crate::types::SortedMatrixKth;

pub fn kth_smallest_in_sorted_matrix(
    matrix: &[Vec<i64>],
    k: usize,
) -> Option<SortedMatrixKth> {
    let rows = matrix.len();
    if rows == 0 || k == 0 {
        return None;
    }
    let cols = matrix[0].len();
    if cols == 0 || matrix.iter().any(|row| row.len() != cols) {
        return None;
    }
    let total_cells = rows.checked_mul(cols)?;
    if k > total_cells {
        return None;
    }
    for r in 0..rows {
        for c in 1..cols {
            if matrix[r][c - 1] > matrix[r][c] {
                return None;
            }
        }
    }
    for c in 0..cols {
        for r in 1..rows {
            if matrix[r - 1][c] > matrix[r][c] {
                return None;
            }
        }
    }
    let mut low = matrix[0][0];
    let mut high = matrix[rows - 1][cols - 1];
    let mut probes = 0usize;
    while low < high {
        let mid = (low as i128 + (high as i128 - low as i128) / 2) as i64;
        let mut count = 0usize;
        let mut r = 0usize;
        let mut c = cols as isize - 1;
        while r < rows && c >= 0 {
            probes += 1;
            if matrix[r][c as usize] <= mid {
                count += c as usize + 1;
                r += 1;
            } else {
                c -= 1;
            }
        }
        if count >= k {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    Some(SortedMatrixKth { value: low, probes })
}
