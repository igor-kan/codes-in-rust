use crate::types::HitsResult;

fn normalize(vector: &mut [f64]) {
    let norm = vector.iter().map(|value| value * value).sum::<f64>().sqrt();
    if norm > 0.0 {
        for value in vector.iter_mut() {
            *value /= norm;
        }
    }
}

pub fn hits_scores(node_count: usize, edges: &[(usize, usize)], iterations: usize) -> HitsResult {
    let initial = 1.0 / (node_count.max(1) as f64).sqrt();
    let mut hubs = vec![initial; node_count];
    let mut authorities = hubs.clone();
    let mut performed = 0usize;
    for _ in 0..iterations {
        let mut next_authorities = vec![0.0f64; node_count];
        for &(from, to) in edges {
            if from < node_count && to < node_count {
                next_authorities[to] += hubs[from];
            }
        }
        normalize(&mut next_authorities);
        let mut next_hubs = vec![0.0f64; node_count];
        for &(from, to) in edges {
            if from < node_count && to < node_count {
                next_hubs[from] += next_authorities[to];
            }
        }
        normalize(&mut next_hubs);
        hubs = next_hubs;
        authorities = next_authorities;
        performed += 1;
    }
    HitsResult {
        hubs,
        authorities,
        iterations: performed,
    }
}
