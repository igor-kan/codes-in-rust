#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapSnapshot {
    pub text: String,
    pub cursor: usize,
    pub length: usize,
}

pub const MODULE_TAG: &str = "gap_buffer_text_rs_d62";
