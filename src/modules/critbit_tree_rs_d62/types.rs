#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefixMatch {
    pub key: String,
    pub val: i64,
}

#[derive(Debug, Clone)]
pub struct CritBitNode {
    pub crit: usize,
    pub left: usize,
    pub right: usize,
    pub key: Option<String>,
    pub val: i64,
}

pub const MODULE_TAG: &str = "critbit_tree_rs_d62";
