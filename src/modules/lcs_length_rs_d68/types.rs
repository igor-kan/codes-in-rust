#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LcsResult {
    pub length: usize,
    pub sequence: Vec<u8>,
}

pub const MODULE_TAG: &str = "lcs_length_rs_d68";
