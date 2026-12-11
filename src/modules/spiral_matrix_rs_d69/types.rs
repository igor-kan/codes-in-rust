#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpiralOrder {
    pub rows: usize,
    pub cols: usize,
    pub order: Vec<i64>,
}

pub const MODULE_TAG: &str = "spiral_matrix_rs_d69";
