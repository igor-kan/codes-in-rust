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
fn test_prop_alpha_beta_minimax_d72() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::alpha_beta_minimax;
    let plain = |leaves: &[i64], depth: u32, max_to_move: bool| -> i64 {
        let leaf_base = (1usize << depth) - 1;
        fn rec(
            leaves: &[i64],
            node: usize,
            remaining: u32,
            leaf_base: usize,
            is_max: bool,
        ) -> i64 {
            if remaining == 0 {
                return leaves[node - leaf_base];
            }
            let left = rec(leaves, node * 2 + 1, remaining - 1, leaf_base, !is_max);
            let right = rec(leaves, node * 2 + 2, remaining - 1, leaf_base, !is_max);
            if is_max {
                left.max(right)
            } else {
                left.min(right)
            }
        }
        rec(leaves, 0, depth, leaf_base, max_to_move)
    };
    let mut seed: u64 = 720700;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let depth = 1 + (seed % 6) as u32;
        let leaf_count = 1usize << depth;
        let mut leaves = vec![0i64; leaf_count];
        for slot in leaves.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = (seed % 201) as i64 - 100;
        }
        for max_to_move in [true, false] {
            let got = alpha_beta_minimax(&leaves, depth, max_to_move);
            let want = plain(&leaves, depth, max_to_move);
            assert_eq!(got.value, want, "trial {trial} max {max_to_move}");
            let total_nodes = (1usize << (depth + 1)) - 1;
            assert!(
                got.visited >= 1 && got.visited <= total_nodes,
                "trial {trial} visited bound"
            );
            assert!(got.pruned <= got.visited, "trial {trial} pruned bound");
            let again = alpha_beta_minimax(&leaves, depth, max_to_move);
            assert_eq!(again, got, "trial {trial} deterministic");
        }
        let negated: Vec<i64> = leaves.iter().map(|&v| -v).collect();
        let pos = alpha_beta_minimax(&leaves, depth, true);
        let neg = alpha_beta_minimax(&negated, depth, false);
        assert_eq!(neg.value, -pos.value, "trial {trial} negation symmetry");
    }
}
