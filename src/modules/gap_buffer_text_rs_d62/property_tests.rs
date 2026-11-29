#![allow(dead_code)]
mod types;
mod errors;
mod interface;
mod core;
mod validation;
mod fast_path;
mod concurrent;
mod invariants;

#[test]
fn test_prop_gap_buffer_text_rs_d62() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut g = crate::core::GapBuffer::new(8);
    let mut reference: Vec<u8> = Vec::new();
    let mut cursor = 0usize;
    let mut seed = 0x0123456789abcdefu64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed
    };
    for step in 0..500 {
        let choice = next() % 100;
        if choice < 40 {
            let n = (next() % 5) as usize + 1;
            let mut ins = Vec::with_capacity(n);
            for _ in 0..n {
                ins.push(b'a' + (next() % 6) as u8);
            }
            g.insert(std::str::from_utf8(&ins).expect("ascii"));
            let mut merged = Vec::with_capacity(reference.len() + n);
            merged.extend_from_slice(&reference[..cursor]);
            merged.extend_from_slice(&ins);
            merged.extend_from_slice(&reference[cursor..]);
            reference = merged;
            cursor += n;
        } else if choice < 65 {
            let n = ((next() % 7) as usize).min(cursor);
            g.delete_back(n);
            reference.drain(cursor - n..cursor);
            cursor -= n;
        } else if choice < 85 {
            let n = ((next() % 7) as usize).min(cursor);
            g.move_left(n);
            cursor -= n;
        } else {
            let n = ((next() % 7) as usize).min(reference.len() - cursor);
            g.move_right(n);
            cursor += n;
        }
        let want = String::from_utf8(reference.clone()).expect("ascii");
        assert_eq!(g.cursor(), cursor, "step {step} cursor");
        assert_eq!(g.text(), want, "step {step} text");
        assert_eq!(g.len(), reference.len(), "step {step} length");
    }
    assert!(!reference.is_empty());
    assert_eq!(g.snapshot().cursor, cursor);
}
