//! Simplified Timsort combining natural run detection, insertion sort, and merging.

const MIN_RUN: usize = 16;

fn insertion_sort<T: Ord>(arr: &mut [T]) {
    for i in 1..arr.len() {
        let mut j = i;
        while j > 0 && arr[j] < arr[j - 1] {
            arr.swap(j, j - 1);
            j -= 1;
        }
    }
}

fn merge_runs<T: Ord + Clone>(arr: &mut [T], mid: usize) {
    let left = arr[..mid].to_vec();
    let right = arr[mid..].to_vec();
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            arr[k] = left[i].clone();
            i += 1;
        } else {
            arr[k] = right[j].clone();
            j += 1;
        }
        k += 1;
    }
    while i < left.len() {
        arr[k] = left[i].clone();
        i += 1;
        k += 1;
    }
    while j < right.len() {
        arr[k] = right[j].clone();
        j += 1;
        k += 1;
    }
}

/// Sorts `arr` stably by detecting natural ascending/descending runs and merging them.
pub fn timsort_runs<T: Ord + Clone>(arr: &mut [T]) {
    let n = arr.len();
    if n <= 1 {
        return;
    }
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < n {
        let mut end = i + 1;
        if end < n {
            if arr[end] < arr[i] {
                while end < n && arr[end] < arr[end - 1] {
                    end += 1;
                }
                arr[i..end].reverse();
            } else {
                while end < n && arr[end] >= arr[end - 1] {
                    end += 1;
                }
            }
        }
        let target_end = (i + MIN_RUN).min(n);
        if end < target_end {
            end = target_end;
            insertion_sort(&mut arr[i..end]);
        }
        runs.push((i, end));
        i = end;
    }

    while runs.len() > 1 {
        let mut next = Vec::with_capacity(runs.len().div_ceil(2));
        let mut idx = 0;
        while idx + 1 < runs.len() {
            let (s1, e1) = runs[idx];
            let (_, e2) = runs[idx + 1];
            merge_runs(&mut arr[s1..e2], e1 - s1);
            next.push((s1, e2));
            idx += 2;
        }
        if idx < runs.len() {
            next.push(runs[idx]);
        }
        runs = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_mixed_and_reverse_data() {
        let mut data = vec![42, 7, 19, 3, 19, 100, -5, 0, 88, 12, 1, 2, 3, 4, 5, 99, 50, -10];
        let mut expected = data.clone();
        expected.sort();
        timsort_runs(&mut data);
        assert_eq!(data, expected);
    }

    #[test]
    fn sorts_descending_array() {
        let mut data: Vec<i32> = (0..64).rev().collect();
        timsort_runs(&mut data);
        assert_eq!(data, (0..64).collect::<Vec<_>>());
    }
}
