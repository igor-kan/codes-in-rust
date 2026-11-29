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
fn test_unit_gap_buffer_text_rs_d62() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let mut g = crate::core::GapBuffer::new(4);
    g.insert("hello");
    assert_eq!(g.cursor(), 5);
    assert_eq!(g.len(), 5);
    assert_eq!(g.text(), "hello");
    assert_eq!(g.move_left(2), 2);
    assert_eq!(g.cursor(), 3);
    g.insert("LL");
    assert_eq!(g.text(), "helLLlo");
    assert_eq!(g.cursor(), 5);
    assert_eq!(g.delete_back(3), 3);
    assert_eq!(g.text(), "helo");
    assert_eq!(g.cursor(), 2);
    assert_eq!(g.move_right(1), 1);
    assert_eq!(g.text(), "helo");
    assert_eq!(g.cursor(), 3);
    assert_eq!(g.move_left(100), 3);
    assert_eq!(g.cursor(), 0);
    assert_eq!(g.text(), "helo");
    g.insert("AB");
    assert_eq!(g.text(), "ABhelo");
    assert_eq!(g.delete_back(0), 0);
    assert_eq!(g.delete_back(100), 2);
    assert_eq!(g.text(), "helo");
    assert_eq!(g.cursor(), 0);
    assert_eq!(g.move_right(100), 4);
    assert_eq!(g.cursor(), g.len());
    g.insert("!");
    assert_eq!(g.text(), "helo!");
    let mut empty = crate::core::GapBuffer::new(1);
    assert_eq!(empty.text(), "");
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.delete_back(5), 0);
    assert_eq!(empty.snapshot().length, 0);
    assert!(crate::invariants::ensure(true).is_ok());
}
