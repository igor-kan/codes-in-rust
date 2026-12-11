use crate::types::SpiralOrder;

pub fn spiral_traverse(matrix: &[Vec<i64>]) -> SpiralOrder {
    let rows = matrix.len();
    if rows == 0 {
        return SpiralOrder { rows: 0, cols: 0, order: Vec::new() };
    }
    let cols = matrix[0].len();
    if matrix.iter().any(|row| row.len() != cols) {
        return SpiralOrder { rows, cols: 0, order: Vec::new() };
    }
    let mut order = Vec::with_capacity(rows * cols);
    let mut top: isize = 0;
    let mut bottom: isize = rows as isize - 1;
    let mut left: isize = 0;
    let mut right: isize = cols as isize - 1;
    while top <= bottom && left <= right {
        let mut c = left;
        while c <= right {
            order.push(matrix[top as usize][c as usize]);
            c += 1;
        }
        top += 1;
        let mut r = top;
        while r <= bottom {
            order.push(matrix[r as usize][right as usize]);
            r += 1;
        }
        right -= 1;
        if top <= bottom {
            let mut c = right;
            while c >= left {
                order.push(matrix[bottom as usize][c as usize]);
                c -= 1;
            }
            bottom -= 1;
        }
        if left <= right {
            let mut r = bottom;
            while r >= top {
                order.push(matrix[r as usize][left as usize]);
                r -= 1;
            }
            left += 1;
        }
    }
    SpiralOrder { rows, cols, order }
}
