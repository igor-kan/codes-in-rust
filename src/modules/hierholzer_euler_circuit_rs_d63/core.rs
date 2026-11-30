use crate::errors::ModError;
use crate::types::DirectedEdge;

pub fn eulerian_circuit(n: usize, edges: &[DirectedEdge]) -> Result<Vec<usize>, ModError> {
    if n == 0 {
        return Err(ModError::EmptyInput);
    }
    let mut adjacency: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    let mut indegree = vec![0i64; n];
    let mut outdegree = vec![0i64; n];
    for (id, edge) in edges.iter().enumerate() {
        if edge.from >= n || edge.to >= n {
            return Err(ModError::InvalidInput("edge endpoint is out of range"));
        }
        adjacency[edge.from].push((edge.to, id));
        outdegree[edge.from] += 1;
        indegree[edge.to] += 1;
    }
    let mut start = 0usize;
    let mut start_set = false;
    for vertex in 0..n {
        if indegree[vertex] != outdegree[vertex] {
            return Err(ModError::InvalidInput("graph is not degree-balanced"));
        }
        if outdegree[vertex] > 0 && !start_set {
            start = vertex;
            start_set = true;
        }
    }
    if edges.is_empty() {
        return Ok(vec![start]);
    }
    let mut used = vec![false; edges.len()];
    let mut cursor = vec![0usize; n];
    let mut stack = vec![start];
    let mut circuit = Vec::with_capacity(edges.len() + 1);
    while let Some(&vertex) = stack.last() {
        if cursor[vertex] < adjacency[vertex].len() {
            let (next, id) = adjacency[vertex][cursor[vertex]];
            cursor[vertex] += 1;
            if used[id] {
                continue;
            }
            used[id] = true;
            stack.push(next);
        } else {
            circuit.push(vertex);
            stack.pop();
        }
    }
    if circuit.len() != edges.len() + 1 || used.iter().any(|&flag| !flag) {
        return Err(ModError::InvalidInput("graph edges do not form one circuit"));
    }
    circuit.reverse();
    Ok(circuit)
}
