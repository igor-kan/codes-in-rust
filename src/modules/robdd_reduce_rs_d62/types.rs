#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BddStats {
    pub nodes: usize,
    pub vars: usize,
}

pub const BDD_FALSE: usize = 0;
pub const BDD_TRUE: usize = 1;

pub const MODULE_TAG: &str = "robdd_reduce_rs_d62";
