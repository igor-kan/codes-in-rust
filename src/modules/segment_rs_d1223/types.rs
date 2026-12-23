#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Affine {
    pub mul: i64,
    pub add: i64,
}

pub const MODULE_TAG: &str = "segment_rs_d1223";
