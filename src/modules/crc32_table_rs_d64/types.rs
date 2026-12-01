#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crc32Digest {
    pub value: u32,
    pub length: usize,
}

pub const CRC32_INITIAL: u32 = 0xFFFF_FFFF;

pub const MODULE_TAG: &str = "crc32_table_rs_d64";
