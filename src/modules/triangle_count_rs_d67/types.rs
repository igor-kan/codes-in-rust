#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphEdge {
    pub u: usize,
    pub v: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriangleReport {
    pub total: i64,
    pub per_node: Vec<i64>,
}

pub const MODULE_TAG: &str = "triangle_count_rs_d67";
