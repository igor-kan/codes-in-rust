pub fn kmp_positions(haystack: &[u8], needle: &[u8]) -> Vec<usize> {
    let m = needle.len();
    if m == 0 { return Vec::new(); }
    let mut pi = vec![0usize; m];
    for i in 1..m {
        let mut j = pi[i - 1];
        while j > 0 && needle[i] != needle[j] { j = pi[j - 1]; }
        if needle[i] == needle[j] { j += 1; }
        pi[i] = j;
    }
    let mut hits = Vec::new();
    let mut j = 0usize;
    for (i, &b) in haystack.iter().enumerate() {
        while j > 0 && b != needle[j] { j = pi[j - 1]; }
        if b == needle[j] { j += 1; }
        if j == m { hits.push(i + 1 - m); j = pi[j - 1]; }
    }
    hits
}
