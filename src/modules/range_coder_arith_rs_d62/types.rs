#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoderStats {
    pub input_bytes: usize,
    pub output_bytes: usize,
}

pub const CODER_EOF: usize = 256;
pub const CODER_ALPHABET: usize = 257;

pub const MODULE_TAG: &str = "range_coder_arith_rs_d62";
