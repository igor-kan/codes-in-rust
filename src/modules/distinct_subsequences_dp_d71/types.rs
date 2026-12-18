#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DistinctResult {
    pub count: i64,
    pub sealed: bool,
}

pub const MODULE_TAG: &str = "distinct_subsequences_dp_d71";
