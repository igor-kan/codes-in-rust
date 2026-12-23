#[derive(Clone, Copy, Debug)]
pub struct CacheInfo {
    pub cap: usize,
    pub len: usize,
}

pub const MODULE_TAG: &str = "lru_indexed_rs_d1223";
