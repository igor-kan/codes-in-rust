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
fn test_prop_ahul_tree_isomorphism_rs_d65() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::trees_isomorphic;
    use crate::types::TreeEdge;
    let min_all_roots = |n: usize, edges: &[TreeEdge]| -> String {
        if n == 0 {
            return String::new();
        }
        let mut best: Option<String> = None;
        for root in 0..n {
            let candidate = crate::core::rooted_canonical(n, edges, root);
            match &best {
                Some(current) => {
                    if candidate < *current {
                        best = Some(candidate);
                    }
                }
                None => best = Some(candidate),
            }
        }
        best.unwrap_or_default()
    };
    let mut seed: u64 = 777001;
    for trial in 0..40 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let n = 1 + (seed % 10) as usize;
        let mut edges_a = Vec::new();
        for v in 1..n {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let p = (seed % (v as u64)) as usize;
            edges_a.push(TreeEdge { u: p, v });
        }
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let m = 1 + (seed % 10) as usize;
        let mut edges_b = Vec::new();
        for v in 1..m {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let p = (seed % (v as u64)) as usize;
            edges_b.push(TreeEdge { u: p, v });
        }
        let mut perm: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let j = (seed % ((i + 1) as u64)) as usize;
            perm.swap(i, j);
        }
        let relabeled: Vec<TreeEdge> = edges_a
            .iter()
            .map(|e| TreeEdge { u: perm[e.u], v: perm[e.v] })
            .collect();
        let self_report = trees_isomorphic(n, &edges_a, n, &relabeled);
        assert!(self_report.isomorphic);
        let cross = trees_isomorphic(n, &edges_a, m, &edges_b);
        let invariant_equal = min_all_roots(n, &edges_a) == min_all_roots(m, &edges_b);
        assert_eq!(cross.isomorphic, invariant_equal, "trial {}", trial);
    }
}
