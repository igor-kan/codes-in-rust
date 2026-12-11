use crate::types::PermutationStep;

pub fn next_permutation(values: &[i64]) -> PermutationStep {
    let mut out = values.to_vec();
    let n = out.len();
    if n < 2 {
        return PermutationStep { changed: false, values: out };
    }
    let mut pivot: Option<usize> = None;
    for i in (0..n - 1).rev() {
        if out[i] < out[i + 1] {
            pivot = Some(i);
            break;
        }
    }
    let Some(i) = pivot else {
        return PermutationStep { changed: false, values: out };
    };
    let mut j = n - 1;
    while out[j] <= out[i] {
        j -= 1;
    }
    out.swap(i, j);
    out[i + 1..].reverse();
    PermutationStep { changed: true, values: out }
}
