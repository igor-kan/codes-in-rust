pub fn count_substring_rk(text: &[u8], pat: &[u8]) -> usize {
    let (n, m) = (text.len(), pat.len());
    if m == 0 || m > n { return 0; }
    let (base, modu) = (131u64, 1_000_000_007u64);
    let (mut ph, mut th, mut pw) = (0u64, 0u64, 1u64);
    for i in 0..m {
        ph = (ph * base + pat[i] as u64) % modu;
        th = (th * base + text[i] as u64) % modu;
        if i > 0 { pw = (pw * base) % modu; }
    }
    let mut hits = 0usize;
    for i in 0..=(n - m) {
        if th == ph && &text[i..i + m] == pat { hits += 1; }
        if i < n - m {
            let drop = (text[i] as u64 * pw) % modu;
            th = ((th + modu - drop) * base + text[i + m] as u64) % modu;
        }
    }
    hits
}
