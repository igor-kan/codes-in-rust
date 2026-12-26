//! Suffix array construction (prefix doubling) and Kasai's LCP array algorithm.

/// Builds the suffix array of `s` in O(n log^2 n) time.
pub fn suffix_array(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    if n == 0 {
        return Vec::new();
    }
    let mut sa: Vec<usize> = (0..n).collect();
    let mut rank: Vec<i32> = s.iter().map(|&b| b as i32).collect();
    let mut tmp = vec![0i32; n];
    let mut k = 1usize;

    while k < n {
        sa.sort_by_key(|&i| (rank[i], if i + k < n { rank[i + k] } else { -1 }));
        tmp[sa[0]] = 0;
        for w in sa.windows(2) {
            let (prev, curr) = (w[0], w[1]);
            let prev_key = (rank[prev], if prev + k < n { rank[prev + k] } else { -1 });
            let curr_key = (rank[curr], if curr + k < n { rank[curr + k] } else { -1 });
            tmp[curr] = tmp[prev] + i32::from(prev_key != curr_key);
        }
        rank.copy_from_slice(&tmp);
        if rank[sa[n - 1]] == (n - 1) as i32 {
            break;
        }
        k *= 2;
    }
    sa
}

/// Computes the Longest Common Prefix (LCP) array for adjacent suffixes in `sa` via Kasai's algorithm.
pub fn lcp_array(s: &[u8], sa: &[usize]) -> Vec<usize> {
    let n = s.len();
    if n == 0 {
        return Vec::new();
    }
    let mut inv = vec![0usize; n];
    for (pos, &idx) in sa.iter().enumerate() {
        inv[idx] = pos;
    }
    let mut lcp = vec![0usize; n];
    let mut h = 0usize;
    for i in 0..n {
        if inv[i] > 0 {
            let j = sa[inv[i] - 1];
            while i + h < n && j + h < n && s[i + h] == s[j + h] {
                h += 1;
            }
            lcp[inv[i]] = h;
            h = h.saturating_sub(1);
        }
    }
    lcp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banana_suffix_and_lcp() {
        let s = b"banana";
        let sa = suffix_array(s);
        assert_eq!(sa, vec![5, 3, 1, 0, 4, 2]);
        let lcp = lcp_array(s, &sa);
        assert_eq!(lcp, vec![0, 1, 3, 0, 0, 2]);
    }
}
