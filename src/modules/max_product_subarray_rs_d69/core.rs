use crate::types::ProductState;

pub fn max_product_subarray(values: &[i64]) -> i64 {
    if values.is_empty() {
        return 0;
    }
    let mut state = ProductState { max: values[0], min: values[0] };
    let mut best = values[0];
    for &v in &values[1..] {
        let a = state.max * v;
        let b = state.min * v;
        let hi = a.max(b).max(v);
        let lo = a.min(b).min(v);
        state = ProductState { max: hi, min: lo };
        if hi > best {
            best = hi;
        }
    }
    best
}
