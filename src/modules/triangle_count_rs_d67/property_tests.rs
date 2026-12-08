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
fn test_prop_triangle_count_rs_d67() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::count_triangles;
    use crate::types::GraphEdge;
    let brute = |n: usize, edges: &[GraphEdge]| -> (i64, Vec<i64>) {
        let mut adj = vec![vec![false; n]; n];
        for e in edges {
            if e.u >= n || e.v >= n || e.u == e.v {
                continue;
            }
            adj[e.u][e.v] = true;
            adj[e.v][e.u] = true;
        }
        let mut per = vec![0i64; n];
        let mut total = 0i64;
        for a in 0..n {
            for b in (a + 1)..n {
                if !adj[a][b] {
                    continue;
                }
                for c in (b + 1)..n {
                    if adj[a][c] && adj[b][c] {
                        total += 1;
                        per[a] += 1;
                        per[b] += 1;
                        per[c] += 1;
                    }
                }
            }
        }
        (total, per)
    };
    let mut seed: u64 = 20251234;
    for trial in 0..80 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 1 + (seed % 9) as usize;
        let edge_count = (seed % (n as u64 * 3 + 1)) as usize;
        let mut edges = Vec::with_capacity(edge_count * 2);
        for k in 0..edge_count {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u = (seed % (n as u64)) as usize;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let v = (seed % (n as u64)) as usize;
            edges.push(GraphEdge { u, v });
            if k % 5 == 0 {
                edges.push(GraphEdge { u: v, v: u });
            }
        }
        let report = count_triangles(n, &edges);
        let (want_total, want_per) = brute(n, &edges);
        assert_eq!(report.total, want_total, "trial {trial}");
        let mut incidence = 0i64;
        for i in 0..n {
            assert_eq!(report.per_node[i], want_per[i], "trial {trial} node {i}");
            incidence += report.per_node[i];
        }
        assert_eq!(incidence, report.total * 3, "trial {trial}");
    }
}
