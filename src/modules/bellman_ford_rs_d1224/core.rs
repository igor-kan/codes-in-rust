pub fn bellman_ford(n: usize, src: usize, edges: &[(usize, usize, i64)]) -> Option<Vec<i64>> {
    let inf = i64::MAX / 4;
    let mut dist = vec![inf; n];
    dist[src] = 0;
    for _ in 0..(n - 1) {
        let mut changed = false;
        for &(u, v, w) in edges {
            if dist[u] < inf && dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
                changed = true;
            }
        }
        if !changed { break; }
    }
    for &(u, v, w) in edges {
        if dist[u] < inf && dist[u] + w < dist[v] { return None; }
    }
    Some(dist)
}
