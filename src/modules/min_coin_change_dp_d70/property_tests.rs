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
fn test_prop_min_coin_change_dp_d70() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::min_coins;
    use std::collections::VecDeque;
    fn bfs(coins: &[i32], amount: i32) -> i64 {
        if amount < 0 {
            return -1;
        }
        let target = amount as usize;
        let mut dist = vec![-1i64; target + 1];
        dist[0] = 0;
        let mut queue = VecDeque::new();
        queue.push_back(0usize);
        while let Some(cur) = queue.pop_front() {
            for &coin in coins {
                if coin <= 0 {
                    continue;
                }
                let next = cur + coin as usize;
                if next <= target && dist[next] == -1 {
                    dist[next] = dist[cur] + 1;
                    queue.push_back(next);
                }
            }
        }
        dist[target]
    }
    let mut seed: u64 = 700300;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let coin_count = 1 + (seed % 4) as usize;
        let mut coins = vec![0i32; coin_count];
        for slot in coins.iter_mut() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *slot = 1 + (seed % 8) as i32;
        }
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let amount = (seed % 31) as i32;
        let got = min_coins(&coins, amount);
        let want = bfs(&coins, amount);
        assert_eq!(got.feasible, want >= 0, "trial {trial} feasible");
        if got.feasible {
            assert_eq!(got.coins as i64, want, "trial {trial} coins");
            if amount > 0 {
                assert!(got.coins >= 1, "trial {trial} non-positive coins");
                assert!(got.coins <= amount as usize, "trial {trial} coin bound");
            }
        } else {
            assert_eq!(got.coins, 0, "trial {trial} infeasible coins");
        }
    }
}
