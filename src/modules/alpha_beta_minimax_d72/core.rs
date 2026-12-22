use crate::types::MinimaxResult;

fn search(
    leaves: &[i64],
    node: usize,
    remaining: u32,
    leaf_base: usize,
    is_max: bool,
    mut alpha: i64,
    mut beta: i64,
    visited: &mut usize,
    pruned: &mut usize,
) -> i64 {
    *visited += 1;
    if remaining == 0 {
        return leaves[node - leaf_base];
    }
    if is_max {
        let mut value = i64::MIN;
        for offset in 0..2usize {
            let child = node * 2 + 1 + offset;
            let score = search(
                leaves,
                child,
                remaining - 1,
                leaf_base,
                false,
                alpha,
                beta,
                visited,
                pruned,
            );
            if score > value {
                value = score;
            }
            if value > alpha {
                alpha = value;
            }
            if alpha >= beta {
                *pruned += 1;
                break;
            }
        }
        value
    } else {
        let mut value = i64::MAX;
        for offset in 0..2usize {
            let child = node * 2 + 1 + offset;
            let score = search(
                leaves,
                child,
                remaining - 1,
                leaf_base,
                true,
                alpha,
                beta,
                visited,
                pruned,
            );
            if score < value {
                value = score;
            }
            if value < beta {
                beta = value;
            }
            if alpha >= beta {
                *pruned += 1;
                break;
            }
        }
        value
    }
}

pub fn alpha_beta_minimax(
    leaves: &[i64],
    depth: u32,
    max_to_move: bool,
) -> MinimaxResult {
    if depth > 24 {
        return MinimaxResult { value: 0, visited: 0, pruned: 0 };
    }
    let leaf_count = 1usize << depth;
    if leaves.len() < leaf_count {
        return MinimaxResult { value: 0, visited: 0, pruned: 0 };
    }
    let leaf_base = leaf_count - 1;
    let mut visited = 0usize;
    let mut pruned = 0usize;
    let value = search(
        leaves,
        0,
        depth,
        leaf_base,
        max_to_move,
        i64::MIN,
        i64::MAX,
        &mut visited,
        &mut pruned,
    );
    MinimaxResult { value, visited, pruned }
}
