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
fn test_prop_konig_min_vertex_cover_d72() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::min_vertex_cover;
    let brute = |nl: usize, nr: usize, edges: &[(usize, usize)]| -> usize {
        let total = nl + nr;
        let mut best = usize::MAX;
        for mask in 0..(1u32 << total) {
            let mut ok = true;
            for &(u, v) in edges {
                if u >= nl || v >= nr {
                    continue;
                }
                let left_in = ((mask >> u) & 1) == 1;
                let right_in = ((mask >> (nl + v)) & 1) == 1;
                if !left_in && !right_in {
                    ok = false;
                    break;
                }
            }
            if ok {
                let chosen = mask.count_ones() as usize;
                if chosen < best {
                    best = chosen;
                }
            }
        }
        best
    };
    let mut seed: u64 = 720100;
    for trial in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let nl = 1 + (seed % 5) as usize;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let nr = 1 + (seed % 5) as usize;
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for u in 0..nl {
            for v in 0..nr {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                if seed % 100 < 40 {
                    edges.push((u, v));
                }
            }
        }
        let got = min_vertex_cover(nl, nr, &edges);
        assert_eq!(got.cover_left.len(), nl, "trial {trial} left length");
        assert_eq!(got.cover_right.len(), nr, "trial {trial} right length");
        let mut count = 0usize;
        for &flag in &got.cover_left {
            if flag {
                count += 1;
            }
        }
        for &flag in &got.cover_right {
            if flag {
                count += 1;
            }
        }
        assert_eq!(count, got.size, "trial {trial} size accounting");
        for &(u, v) in &edges {
            assert!(
                got.cover_left[u] || got.cover_right[v],
                "trial {trial} uncovered edge"
            );
        }
        let want = brute(nl, nr, &edges);
        assert_eq!(got.size, want, "trial {trial} minimality");
        let again = min_vertex_cover(nl, nr, &edges);
        assert_eq!(again, got, "trial {trial} deterministic");
    }
}
