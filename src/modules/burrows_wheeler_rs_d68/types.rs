#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BwtResult {
    pub data: Vec<u8>,
    pub primary: usize,
}

pub const MODULE_TAG: &str = "burrows_wheeler_rs_d68";
