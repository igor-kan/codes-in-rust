#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZeckendorfForm {
    pub indices: Vec<usize>,
    pub total: i64,
}

pub const MODULE_TAG: &str = "zeckendorf_rs_d67";
