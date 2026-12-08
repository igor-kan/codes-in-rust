#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RsLayout {
    pub n: usize,
    pub k: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RsCodeword {
    pub symbols: Vec<u8>,
}

pub const MODULE_TAG: &str = "reed_solomon_erasures_rs_d66";
