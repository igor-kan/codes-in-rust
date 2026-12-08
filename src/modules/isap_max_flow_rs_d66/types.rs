#[derive(Clone, Copy, Debug)]
pub struct FlowEdge {
    pub from: usize,
    pub to: usize,
    pub cap: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlowReport {
    pub max_flow: i64,
}

pub const MODULE_TAG: &str = "isap_max_flow_rs_d66";
