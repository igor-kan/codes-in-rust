//! Repeating-key XOR cipher and bitwise Hamming distance utility.

/// XORs `data` with a repeating `key` and returns the transformed bytes.
///
/// # Panics
/// Panics if `key` is empty.
pub fn repeating_key_xor(data: &[u8], key: &[u8]) -> Vec<u8> {
    assert!(!key.is_empty(), "key must not be empty");
    data.iter()
        .enumerate()
        .map(|(i, &b)| b ^ key[i % key.len()])
        .collect()
}

/// Computes the bitwise Hamming distance between two equal-length byte slices.
///
/// # Panics
/// Panics if `a.len() != b.len()`.
pub fn hamming_distance(a: &[u8], b: &[u8]) -> u32 {
    assert_eq!(a.len(), b.len(), "slices must have equal length");
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| (x ^ y).count_ones())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_roundtrip() {
        let plain = b"Burning 'em, if you ain't quick and nimble";
        let key = b"ICE";
        let enc = repeating_key_xor(plain, key);
        assert_ne!(&enc, plain);
        let dec = repeating_key_xor(&enc, key);
        assert_eq!(&dec, plain);
    }

    #[test]
    fn cryptopals_hamming_distance_vector() {
        assert_eq!(hamming_distance(b"this is a test", b"wokka wokka!!!"), 37);
    }
}
