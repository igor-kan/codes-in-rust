//! Run-length encoding (RLE) and decoding for arbitrary byte slices.

/// Encodes `data` into `(run_length, byte)` pairs (splitting runs longer than 255).
pub fn rle_encode(data: &[u8]) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let val = data[i];
        let mut count = 1u8;
        while i + (count as usize) < data.len()
            && data[i + (count as usize)] == val
            && count < u8::MAX
        {
            count += 1;
        }
        out.push((count, val));
        i += count as usize;
    }
    out
}

/// Decodes `(run_length, byte)` pairs back to the original byte vector.
pub fn rle_decode(runs: &[(u8, u8)]) -> Vec<u8> {
    let total: usize = runs.iter().map(|&(c, _)| c as usize).sum();
    let mut out = Vec::with_capacity(total);
    for &(count, val) in runs {
        out.resize(out.len() + count as usize, val);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_including_long_run() {
        let mut data = vec![b'A'; 300];
        data.extend_from_slice(b"BBBC");
        let encoded = rle_encode(&data);
        assert_eq!(encoded, vec![(255, b'A'), (45, b'A'), (3, b'B'), (1, b'C')]);
        assert_eq!(rle_decode(&encoded), data);
    }
}
