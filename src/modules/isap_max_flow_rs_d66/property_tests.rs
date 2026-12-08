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
fn test_prop_isap_max_flow_rs_d66() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::isap_max_flow;
    use crate::types::FlowEdge;
    let brute = |n: usize, source: usize, sink: usize, edges: &[FlowEdge]| -> i64 {
        let mut best = i64::MAX;
        for mask in 0u32..(1u32 << n) {
            if mask & (1 << source) == 0 || mask & (1 << sink) != 0 {
                continue;
            }
            let mut cut = 0i64;
            for e in edges {
                if e.cap <= 0 {
                    continue;
                }
                if mask & (1 << e.from) != 0 && mask & (1 << e.to) == 0 {
                    cut += e.cap;
                }
            }
            if cut < best {
                best = cut;
            }
        }
        best
    };
    let mut seed: u64 = 99173;
    for trial in 0..50 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = 2 + (seed % 5) as usize;
        let mut edges: Vec<FlowEdge> = Vec::new();
        for _ in 0..(n * 2) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let from = (seed % n as u64) as usize;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let to = (seed % n as u64) as usize;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let cap = (seed % 10) as i64;
            if from != to {
                edges.push(FlowEdge { from, to, cap });
            }
        }
        let got = isap_max_flow(n, 0, n - 1, &edges).max_flow;
        let want = brute(n, 0, n - 1, &edges);
        assert_eq!(got, want, "trial {trial}");
    }
}
