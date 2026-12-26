//! Move-to-Front (MTF) transform encoder and decoder over byte streams.

/// Encodes `input` using Move-to-Front over the 256-byte alphabet.
pub fn mtf_encode(input: &[u8]) -> Vec<u8> {
    let mut table: Vec<u8> = (0..=255).collect();
    let mut out = Vec::with_capacity(input.len());
    for &byte in input {
        let pos = table.iter().position(|&b| b == byte).unwrap();
        out.push(pos as u8);
        table[..=pos].rotate_right(1);
    }
    out
}

/// Decodes an MTF-encoded index sequence back to the original bytes.
pub fn mtf_decode(encoded: &[u8]) -> Vec<u8> {
    let mut table: Vec<u8> = (0..=255).collect();
    let mut out = Vec::with_capacity(encoded.len());
    for &pos in encoded {
        let idx = pos as usize;
        let byte = table[idx];
        out.push(byte);
        table[..=idx].rotate_right(1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_locality() {
        let input = b"aaaaabbbbbccccc";
        let enc = mtf_encode(input);
        assert_eq!(enc[1..5], [0, 0, 0, 0]);
        assert_eq!(mtf_decode(&enc), input);
    }
}
