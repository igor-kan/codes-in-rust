use crate::types::ZeckendorfForm;

pub fn fibonacci_table(limit: i64) -> Vec<i64> {
    let mut fib = vec![1i64, 2i64];
    loop {
        let last = fib[fib.len() - 1];
        let prev = fib[fib.len() - 2];
        if last > limit || prev > limit - last {
            break;
        }
        fib.push(last + prev);
    }
    fib
}

pub fn zeckendorf_represent(n: i64) -> ZeckendorfForm {
    if n <= 0 {
        return ZeckendorfForm { indices: Vec::new(), total: 0 };
    }
    let fib = fibonacci_table(n);
    let mut indices: Vec<usize> = Vec::with_capacity(fib.len());
    let mut total = 0i64;
    let mut remaining = n;
    let mut i = fib.len() as isize - 1;
    while i >= 0 {
        let index = i as usize;
        if fib[index] <= remaining {
            indices.push(index);
            total += fib[index];
            remaining -= fib[index];
            i -= 2;
        } else {
            i -= 1;
        }
    }
    indices.reverse();
    ZeckendorfForm { indices, total }
}
