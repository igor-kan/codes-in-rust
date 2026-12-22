use crate::types::PermanentResult;

pub fn permanent(matrix: &[Vec<i64>]) -> PermanentResult {
    let n = matrix.len();
    if n == 0 {
        return PermanentResult { value: 1 };
    }
    if matrix.iter().any(|row| row.len() != n) {
        return PermanentResult { value: 0 };
    }
    let Some(full) = 1usize.checked_shl(n as u32) else {
        return PermanentResult { value: 0 };
    };
    let mut total: i128 = 0;
    for mask in 1..full {
        let mut row_product: i128 = 1;
        for row in matrix.iter() {
            let mut row_sum: i128 = 0;
            for (col, &entry) in row.iter().enumerate() {
                if (mask >> col) & 1 == 1 {
                    row_sum = row_sum.saturating_add(entry as i128);
                }
            }
            row_product = row_product.saturating_mul(row_sum);
        }
        if mask.count_ones() % 2 == 1 {
            total = total.saturating_sub(row_product);
        } else {
            total = total.saturating_add(row_product);
        }
    }
    let value = if n % 2 == 1 { total.saturating_neg() } else { total };
    PermanentResult { value }
}
