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
fn test_prop_robdd_reduce_rs_d62() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let n = 5usize;
    let mut r = crate::core::Robdd::new(n);
    let mut seed = 0x243f6a8885a308d3u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed
    };
    let mut pool: Vec<usize> = (0..n).map(|i| r.variable(i)).collect();
    for _ in 0..8 {
        let a = pool[(next() % pool.len() as u64) as usize];
        let b = pool[(next() % pool.len() as u64) as usize];
        let combined = match next() % 3 {
            0 => r.and(a, b),
            1 => r.or(a, b),
            _ => r.xor(a, b),
        };
        pool.push(combined);
    }
    let root = *pool.last().expect("pool nonempty");
    let mut want = 0u64;
    for mask in 0..(1usize << n) {
        let assignment: Vec<bool> = (0..n).map(|i| mask & (1 << i) != 0).collect();
        if r.evaluate(root, &assignment) {
            want += 1;
        }
    }
    assert_eq!(r.sat_count(root), want);
    assert!(r.sat_count(root) <= 1u64 << n);
    assert!(r.node_count() >= 2);
}
