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
fn test_prop_hits_hub_authority_d73() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    use crate::core::hits_scores;
let normalize = |values: &[f64]| -> f64 {
    values.iter().map(|value| value * value).sum::<f64>().sqrt()
};
let mut seed: u64 = 730400;
for trial in 0..90 {
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let node_count = 1 + (seed % 7) as usize;
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let edge_count = (seed % 13) as usize;
    let mut edges = Vec::with_capacity(edge_count);
    for _ in 0..edge_count {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let from = (seed % (node_count as u64 + 1)) as usize;
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let to = (seed % (node_count as u64 + 1)) as usize;
        edges.push((from, to));
    }
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let iterations = (seed % 10) as usize;
    let result = hits_scores(node_count, &edges, iterations);
    assert_eq!(result.hubs.len(), node_count);
    assert_eq!(result.authorities.len(), node_count);
    assert_eq!(result.iterations, iterations);
    for slice in [&result.hubs[..], &result.authorities[..]] {
        let norm = normalize(slice);
        assert!(norm == 0.0 || (norm - 1.0).abs() < 1e-9, "trial {trial} norm");
        for &value in slice {
            assert!(value.is_finite() && value >= 0.0, "trial {trial} score");
        }
    }
    if iterations > 0 {
        for node in 0..node_count {
            let has_outgoing = edges
                .iter()
                .any(|&(from, to)| from == node && to < node_count);
            let has_incoming = edges
                .iter()
                .any(|&(from, to)| to == node && from < node_count);
            if !has_outgoing {
                assert_eq!(result.hubs[node], 0.0, "trial {trial} outgoing");
            }
            if !has_incoming {
                assert_eq!(result.authorities[node], 0.0, "trial {trial} incoming");
            }
        }
    }
    let repeated = hits_scores(node_count, &edges, iterations);
    assert_eq!(result, repeated, "trial {trial} determinism");
}
}
