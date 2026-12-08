#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixRect {
    pub top: usize,
    pub left: usize,
    pub bottom: usize,
    pub right: usize,
    pub sum: i64,
}

pub const MODULE_TAG: &str = "max_subrectangle_rs_d67";
