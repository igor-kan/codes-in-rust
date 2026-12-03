#[derive(Clone, Copy, Debug)]
pub struct WeightedEdge {
    pub from: usize,
    pub to: usize,
    pub weight: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BiResult {
    pub distance: Option<u64>,
    pub settled: usize,
}

pub const MODULE_TAG: &str = "bidirectional_dijkstra_rs_d65";
