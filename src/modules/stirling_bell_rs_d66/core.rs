use crate::types::StirlingTriangle;

pub fn stirling_second_kind(n: usize, k: usize) -> i64 {
    if k > n {
        return 0;
    }
    if n == 0 && k == 0 {
        return 1;
    }
    if k == 0 {
        return 0;
    }
    let mut row = vec![0i64; k + 1];
    row[0] = 1;
    for _ in 1..=n {
        for j in (1..=k).rev() {
            row[j] = (j as i64) * row[j] + row[j - 1];
        }
        row[0] = 0;
    }
    row[k]
}

pub fn stirling_first_kind(n: usize, k: usize) -> i64 {
    if k > n {
        return 0;
    }
    if n == 0 && k == 0 {
        return 1;
    }
    if k == 0 {
        return 0;
    }
    let mut row = vec![0i64; k + 1];
    row[0] = 1;
    for i in 1..=n {
        for j in (1..=k).rev() {
            row[j] = row[j - 1] + ((i - 1) as i64) * row[j];
        }
        row[0] = 0;
    }
    row[k]
}

pub fn bell_number(n: usize) -> i64 {
    let mut total = 0i64;
    for k in 0..=n {
        total += stirling_second_kind(n, k);
    }
    total
}

pub fn second_kind_triangle(n: usize) -> StirlingTriangle {
    let mut rows = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let mut row = vec![0i64; i + 1];
        for k in 0..=i {
            row[k] = stirling_second_kind(i, k);
        }
        rows.push(row);
    }
    StirlingTriangle { rows }
}
