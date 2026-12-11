#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraySequence {
    pub bits: usize,
    pub codes: Vec<u64>,
}

pub const MAX_GRAY_BITS: usize = 20;

pub const MODULE_TAG: &str = "gray_code_rs_d69";
