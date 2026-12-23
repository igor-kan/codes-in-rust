#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchMeta {
    pub count: usize,
    pub needle_len: usize,
}

pub const MODULE_TAG: &str = "kmp_rs_d1223";
