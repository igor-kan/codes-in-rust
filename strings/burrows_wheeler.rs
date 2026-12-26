//! Burrows-Wheeler Transform (BWT) and its exact inverse.

/// Computes the Burrows-Wheeler Transform of `input`.
///
/// Returns `(transformed_bytes, primary_index)` where `primary_index` is the
/// row of the original string in the sorted cyclic-rotation matrix.
pub fn bwt_encode(input: &[u8]) -> (Vec<u8>, usize) {
    let n = input.len();
    if n == 0 {
        return (Vec::new(), 0);
    }
    let mut indices: Vec<usize> = (0..n).collect();
    indices.sort_by(|&a, &b| {
        for k in 0..n {
            let ca = input[(a + k) % n];
            let cb = input[(b + k) % n];
            if ca != cb {
                return ca.cmp(&cb);
            }
        }
        std::cmp::Ordering::Equal
    });

    let mut out = Vec::with_capacity(n);
    let mut primary = 0;
    for (row, &idx) in indices.iter().enumerate() {
        if idx == 0 {
            primary = row;
        }
        out.push(input[(idx + n - 1) % n]);
    }
    (out, primary)
}

/// Reconstructs the original byte sequence from `(encoded, primary_index)`.
pub fn bwt_decode(encoded: &[u8], primary_index: usize) -> Vec<u8> {
    let n = encoded.len();
    if n == 0 {
        return Vec::new();
    }
    let mut counts = [0usize; 256];
    for &b in encoded {
        counts[b as usize] += 1;
    }
    let mut starts = [0usize; 256];
    let mut acc = 0usize;
    for b in 0..256 {
        starts[b] = acc;
        acc += counts[b];
    }

    let mut occ = [0usize; 256];
    let mut lf = vec![0usize; n];
    for (i, &b) in encoded.iter().enumerate() {
        let idx = b as usize;
        lf[i] = starts[idx] + occ[idx];
        occ[idx] += 1;
    }

    let mut out = vec![0u8; n];
    let mut row = primary_index;
    for i in (0..n).rev() {
        out[i] = encoded[row];
        row = lf[row];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banana_roundtrip() {
        let data = b"banana";
        let (enc, idx) = bwt_encode(data);
        assert_eq!(&enc, b"nnbaaa");
        assert_eq!(bwt_decode(&enc, idx), data);
    }

    #[test]
    fn abracadabra_roundtrip() {
        let data = b"abracadabra$";
        let (enc, idx) = bwt_encode(data);
        assert_eq!(bwt_decode(&enc, idx), data);
    }
}
