//! Rail fence zigzag transposition cipher (encode and decode).

/// Encodes `text` using a rail fence cipher with `rails` rows.
pub fn rail_fence_encode(text: &str, rails: usize) -> String {
    if rails <= 1 || text.is_empty() {
        return text.to_owned();
    }
    let mut rows = vec![Vec::<char>::new(); rails];
    let mut rail: isize = 0;
    let mut dir: isize = 1;
    for ch in text.chars() {
        rows[rail as usize].push(ch);
        if rail == 0 {
            dir = 1;
        } else if rail == (rails - 1) as isize {
            dir = -1;
        }
        rail += dir;
    }
    rows.into_iter().flatten().collect()
}

/// Decodes a rail fence ciphertext encrypted with `rails` rows.
pub fn rail_fence_decode(cipher: &str, rails: usize) -> String {
    if rails <= 1 || cipher.is_empty() {
        return cipher.to_owned();
    }
    let chars: Vec<char> = cipher.chars().collect();
    let n = chars.len();
    let mut pattern = Vec::with_capacity(n);
    let mut rail: isize = 0;
    let mut dir: isize = 1;
    for _ in 0..n {
        pattern.push(rail as usize);
        if rail == 0 {
            dir = 1;
        } else if rail == (rails - 1) as isize {
            dir = -1;
        }
        rail += dir;
    }

    let mut counts = vec![0usize; rails];
    for &r in &pattern {
        counts[r] += 1;
    }

    let mut rows = vec![Vec::<char>::new(); rails];
    let mut offset = 0;
    for (r, &cnt) in counts.iter().enumerate() {
        rows[r] = chars[offset..offset + cnt].to_vec();
        offset += cnt;
    }

    let mut cursors = vec![0usize; rails];
    let mut out = String::with_capacity(cipher.len());
    for r in pattern {
        out.push(rows[r][cursors[r]]);
        cursors[r] += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_and_decode_roundtrip() {
        let msg = "WEAREDISCOVEREDFLEEATONCE";
        let enc = rail_fence_encode(msg, 3);
        assert_eq!(enc, "WECRLTEERDSOEEFEAOCAIVDEN");
        assert_eq!(rail_fence_decode(&enc, 3), msg);
    }

    #[test]
    fn single_rail_is_identity() {
        assert_eq!(rail_fence_encode("HELLO", 1), "HELLO");
        assert_eq!(rail_fence_decode("HELLO", 1), "HELLO");
    }
}
