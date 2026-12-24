#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub lo: i64,
    pub hi: i64,
}

pub const MODULE_TAG: &str = "interval_union_rs_d1224";
