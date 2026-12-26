//! Interpolation search and exponential search on sorted slices.

/// Searches a sorted `i64` slice using linear interpolation probing.
///
/// Average time is O(log log n) on uniformly distributed data.
pub fn interpolation_search(arr: &[i64], target: i64) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }
    let mut lo = 0usize;
    let mut hi = arr.len() - 1;
    while lo <= hi && target >= arr[lo] && target <= arr[hi] {
        if arr[lo] == arr[hi] {
            return (arr[lo] == target).then_some(lo);
        }
        let num = (target as i128 - arr[lo] as i128) * ((hi - lo) as i128);
        let den = arr[hi] as i128 - arr[lo] as i128;
        let pos = lo + (num / den) as usize;
        if arr[pos] == target {
            return Some(pos);
        } else if arr[pos] < target {
            lo = pos + 1;
        } else {
            if pos == 0 {
                break;
            }
            hi = pos - 1;
        }
    }
    None
}

/// Searches a sorted slice by finding an exponential bound then binary searching.
pub fn exponential_search<T: Ord>(arr: &[T], target: &T) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }
    if &arr[0] == target {
        return Some(0);
    }
    let mut bound = 1usize;
    while bound < arr.len() && &arr[bound] <= target {
        bound *= 2;
    }
    let lo = bound / 2;
    let hi = bound.min(arr.len());
    arr[lo..hi].binary_search(target).ok().map(|idx| lo + idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_present_and_missing_elements() {
        let arr: Vec<i64> = (0..50).map(|i| i * 3).collect();
        for (idx, &val) in arr.iter().enumerate() {
            assert_eq!(interpolation_search(&arr, val), Some(idx));
            assert_eq!(exponential_search(&arr, &val), Some(idx));
        }
        assert_eq!(interpolation_search(&arr, -1), None);
        assert_eq!(interpolation_search(&arr, 4), None);
        assert_eq!(exponential_search(&arr, &200), None);
    }
}
