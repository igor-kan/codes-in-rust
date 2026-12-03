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
fn test_prop_push_relabel_flow_rs_d65() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::types::FlowNetwork;
    let brute = |n: usize, edges: &[(usize, usize, i64)], s: usize, t: usize| -> i64 {
        if n == 0 || s >= n || t >= n || s == t {
            return 0;
        }
        let mut best = i64::MAX;
        for mask in 0..(1usize << n) {
            if mask & (1 << s) == 0 || mask & (1 << t) != 0 {
                continue;
            }
            let mut cut = 0i64;
            for &(u, v, cap) in edges {
                if mask & (1 << u) != 0 && mask & (1 << v) == 0 {
                    cut += cap;
                }
            }
            if cut < best {
                best = cut;
            }
        }
        if best == i64::MAX {
            0
        } else {
            best
        }
    };
    let mut seed: u64 = 31415926;
    for trial in 0..60 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let n = 2 + (seed % 7) as usize;
        let mut edges = Vec::new();
        for _ in 0..(n * 2) {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let u = (seed % (n as u64)) as usize;
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let v = (seed % (n as u64)) as usize;
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let cap = (seed % 6) as i64;
            if u != v && cap > 0 {
                edges.push((u, v, cap));
            }
        }
        let mut net = FlowNetwork::new(n);
        for &(u, v, cap) in &edges {
            net.add_edge(u, v, cap);
        }
        let got = net.max_flow(0, n - 1);
        let want = brute(n, &edges, 0, n - 1);
        assert_eq!(got, want, "trial {} n {} edges {:?}", trial, n, edges);
    }
}
