use crate::types::UniqueWindow;

pub fn longest_unique_window(text: &str) -> UniqueWindow {
    let bytes = text.as_bytes();
    let mut last = [-1i64; 256];
    let mut best = UniqueWindow { start: 0, length: 0 };
    let mut start = 0usize;
    for (index, &byte) in bytes.iter().enumerate() {
        let slot = byte as usize;
        let seen = last[slot];
        if seen >= start as i64 {
            start = (seen as usize) + 1;
        }
        last[slot] = index as i64;
        let length = index - start + 1;
        if length > best.length {
            best = UniqueWindow { start, length };
        }
    }
    best
}

pub fn longest_unique_substring(text: &str) -> usize {
    longest_unique_window(text).length
}
