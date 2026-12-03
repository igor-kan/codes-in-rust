#[derive(Clone, Copy, Debug)]
pub struct FlowEdge {
    pub to: usize,
    pub rev: usize,
    pub cap: i64,
}

#[derive(Clone, Debug)]
pub struct FlowNetwork {
    pub n: usize,
    pub adj: Vec<Vec<FlowEdge>>,
}

pub const MODULE_TAG: &str = "push_relabel_flow_rs_d65";
