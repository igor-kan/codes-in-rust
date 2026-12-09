use crate::types::SimilarityScore;

pub fn jaro_similarity(a: &[u8], b: &[u8]) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let window = (a.len().max(b.len()) / 2).saturating_sub(1);
    let mut a_match = vec![false; a.len()];
    let mut b_match = vec![false; b.len()];
    let mut matches = 0usize;
    for i in 0..a.len() {
        let start = i.saturating_sub(window);
        let end = (i + window + 1).min(b.len());
        for j in start..end {
            if !b_match[j] && a[i] == b[j] {
                a_match[i] = true;
                b_match[j] = true;
                matches += 1;
                break;
            }
        }
    }
    if matches == 0 {
        return 0.0;
    }
    let mut mismatches = 0usize;
    let mut k = 0usize;
    for i in 0..a.len() {
        if a_match[i] {
            while !b_match[k] {
                k += 1;
            }
            if a[i] != b[k] {
                mismatches += 1;
            }
            k += 1;
        }
    }
    let m = matches as f64;
    let transpositions = mismatches as f64 / 2.0;
    (m / a.len() as f64 + m / b.len() as f64 + (m - transpositions) / m) / 3.0
}

pub fn jaro_winkler(a: &[u8], b: &[u8]) -> SimilarityScore {
    let jaro = jaro_similarity(a, b);
    let mut prefix = 0usize;
    for (&x, &y) in a.iter().zip(b.iter()).take(4) {
        if x == y {
            prefix += 1;
        } else {
            break;
        }
    }
    let winkler = jaro + prefix as f64 * 0.1 * (1.0 - jaro);
    SimilarityScore { jaro, winkler }
}
