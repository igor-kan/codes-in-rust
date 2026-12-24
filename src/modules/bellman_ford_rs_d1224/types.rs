#[derive(Clone, Copy, Debug)]
pub struct SignedEdge {
    pub u: usize,
    pub v: usize,
    pub w: i64,
}

pub const MODULE_TAG: &str = "bellman_ford_rs_d1224";
