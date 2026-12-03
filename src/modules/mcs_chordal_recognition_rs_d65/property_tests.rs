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
fn test_prop_mcs_chordal_recognition_rs_d65() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::maximum_cardinality_search;
    use crate::types::ChordalEdge;
    let brute_chordal = |n: usize, edges: &[(usize, usize)]| -> bool {
        let mut adj = vec![vec![false; n]; n];
        for &(u, v) in edges {
            if u < n && v < n && u != v {
                adj[u][v] = true;
                adj[v][u] = true;
            }
        }
        for mask in 1..(1usize << n) {
            if mask.count_ones() < 4 {
                continue;
            }
            let mut all_two = true;
            for v in 0..n {
                if mask & (1 << v) == 0 {
                    continue;
                }
                let mut deg = 0;
                for u in 0..n {
                    if mask & (1 << u) != 0 && adj[v][u] {
                        deg += 1;
                    }
                }
                if deg != 2 {
                    all_two = false;
                    break;
                }
            }
            if !all_two {
                continue;
            }
            let start = (0..n).find(|&v| mask & (1 << v) != 0).unwrap();
            let mut seen = vec![false; n];
            let mut stack = vec![start];
            seen[start] = true;
            let mut count = 0usize;
            while let Some(u) = stack.pop() {
                count += 1;
                for w in 0..n {
                    if mask & (1 << w) != 0 && !seen[w] && adj[u][w] {
                        seen[w] = true;
                        stack.push(w);
                    }
                }
            }
            if count == mask.count_ones() as usize {
                return false;
            }
        }
        true
    };
    let brute_max_clique = |n: usize, edges: &[(usize, usize)]| -> usize {
        let mut adj = vec![vec![false; n]; n];
        for &(u, v) in edges {
            if u < n && v < n && u != v {
                adj[u][v] = true;
                adj[v][u] = true;
            }
        }
        let mut best = 0usize;
        for mask in 1..(1usize << n) {
            let mut clique = true;
            for i in 0..n {
                if mask & (1 << i) == 0 {
                    continue;
                }
                for j in (i + 1)..n {
                    if mask & (1 << j) != 0 && !adj[i][j] {
                        clique = false;
                        break;
                    }
                }
                if !clique {
                    break;
                }
            }
            if clique {
                best = best.max(mask.count_ones() as usize);
            }
        }
        best
    };
    let mut seed: u64 = 16180339;
    for trial in 0..50 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let n = 1 + (seed % 7) as usize;
        let mut raw = Vec::new();
        for i in 0..n {
            for j in (i + 1)..n {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                if seed % 2 == 0 {
                    raw.push((i, j));
                }
            }
        }
        let edges: Vec<ChordalEdge> = raw
            .iter()
            .map(|&(u, v)| ChordalEdge { u, v })
            .collect();
        let report = maximum_cardinality_search(n, &edges);
        assert_eq!(report.is_chordal, brute_chordal(n, &raw), "trial {}", trial);
        assert_eq!(report.order.len(), n);
        if report.is_chordal {
            assert_eq!(report.max_clique, brute_max_clique(n, &raw), "trial {}", trial);
        }
    }
}
