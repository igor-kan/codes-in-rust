use crate::types::{GraySequence, MAX_GRAY_BITS};

pub fn gray_encode(value: u64) -> u64 {
    value ^ (value >> 1)
}

pub fn gray_decode(code: u64) -> u64 {
    let mut result = code;
    let mut shifted = code >> 1;
    while shifted != 0 {
        result ^= shifted;
        shifted >>= 1;
    }
    result
}

pub fn build_gray_sequence(bits: usize) -> GraySequence {
    if bits > MAX_GRAY_BITS {
        return GraySequence { bits, codes: Vec::new() };
    }
    let count = 1usize << bits;
    let mut codes = Vec::with_capacity(count);
    for i in 0..count {
        codes.push(gray_encode(i as u64));
    }
    GraySequence { bits, codes }
}
