#[derive(Clone, Debug)]
pub struct SccSummary {
    pub num_components: usize,
    pub labels: Vec<usize>,
}

pub const MODULE_TAG: &str = "scc_tarjan_rs_d1223";
