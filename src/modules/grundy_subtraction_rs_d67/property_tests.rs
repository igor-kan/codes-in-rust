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
fn test_prop_grundy_subtraction_rs_d67() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::subtraction_grundy;
    let mut seed: u64 = 8675309;
    for trial in 0..80 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let limit = 1 + (seed % 30) as usize;
        let move_count = 1 + (seed % 4) as usize;
        let mut moves = vec![0usize; move_count];
        for value in moves.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *value = 1 + (seed % 6) as usize;
        }
        let table = subtraction_grundy(limit, &moves);
        for p in 0..=limit {
            let mut reachable = vec![false; moves.len() + 2];
            for &m in &moves {
                if m <= p {
                    let g = table.values[p - m];
                    if g < reachable.len() {
                        reachable[g] = true;
                    }
                }
            }
            let mut mex = 0usize;
            while mex < reachable.len() && reachable[mex] {
                mex += 1;
            }
            assert_eq!(table.values[p], mex, "trial {trial} position {p}");
            assert_eq!(table.wins[p], mex != 0, "trial {trial} win flag");
        }
    }
}
