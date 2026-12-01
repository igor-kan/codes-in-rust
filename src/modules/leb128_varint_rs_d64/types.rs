#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodedVarint {
    pub value: u64,
    pub consumed: usize,
}

pub const MODULE_TAG: &str = "leb128_varint_rs_d64";
