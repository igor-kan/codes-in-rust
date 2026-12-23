#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopoEdge {
    pub from: usize,
    pub to: usize,
}

pub const MODULE_TAG: &str = "toposort_rs_d1223";
