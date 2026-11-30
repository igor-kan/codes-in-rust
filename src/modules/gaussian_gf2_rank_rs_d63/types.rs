#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gf2Matrix {
    pub rows: Vec<u64>,
    pub cols: usize,
}

pub const MODULE_TAG: &str = "gaussian_gf2_rank_rs_d63";
