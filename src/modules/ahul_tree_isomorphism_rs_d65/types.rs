#[derive(Clone, Copy, Debug)]
pub struct TreeEdge {
    pub u: usize,
    pub v: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoReport {
    pub isomorphic: bool,
    pub canonical_a: String,
    pub canonical_b: String,
    pub center_count: usize,
}

pub const MODULE_TAG: &str = "ahul_tree_isomorphism_rs_d65";
