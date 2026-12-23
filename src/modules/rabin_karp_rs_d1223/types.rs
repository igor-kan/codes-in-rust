#[derive(Clone, Copy, Debug)]
pub struct RkConfig {
    pub base: u64,
    pub modulo: u64,
}

pub const MODULE_TAG: &str = "rabin_karp_rs_d1223";
