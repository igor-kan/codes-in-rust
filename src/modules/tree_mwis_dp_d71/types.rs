#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MwisResult {
    pub weight: i64,
    pub chosen: Vec<bool>,
}

pub const MODULE_TAG: &str = "tree_mwis_dp_d71";
