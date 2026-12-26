//! Kruskal's algorithm for Minimum Spanning Tree (MST) using Union-Find.

/// An undirected weighted edge `(u, v, weight)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub u: usize,
    pub v: usize,
    pub weight: i64,
}

struct Dsu {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
        } else {
            self.parent[rb] = ra;
            if self.rank[ra] == self.rank[rb] {
                self.rank[ra] += 1;
            }
        }
        true
    }
}

/// Computes the MST total weight and selected edges for an undirected graph of `n` vertices.
pub fn kruskal_mst(n: usize, edges: &[Edge]) -> (i64, Vec<Edge>) {
    let mut sorted = edges.to_vec();
    sorted.sort_by_key(|e| e.weight);
    let mut dsu = Dsu::new(n);
    let mut total = 0i64;
    let mut chosen = Vec::new();
    for e in sorted {
        if dsu.union(e.u, e.v) {
            total += e.weight;
            chosen.push(e);
            if chosen.len() + 1 == n {
                break;
            }
        }
    }
    (total, chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_minimum_spanning_tree() {
        let edges = vec![
            Edge { u: 0, v: 1, weight: 4 },
            Edge { u: 0, v: 2, weight: 3 },
            Edge { u: 1, v: 2, weight: 1 },
            Edge { u: 1, v: 3, weight: 2 },
            Edge { u: 2, v: 3, weight: 4 },
            Edge { u: 3, v: 4, weight: 2 },
            Edge { u: 4, v: 5, weight: 6 },
        ];
        let (cost, mst) = kruskal_mst(6, &edges);
        assert_eq!(cost, 14);
        assert_eq!(mst.len(), 5);
    }
}
