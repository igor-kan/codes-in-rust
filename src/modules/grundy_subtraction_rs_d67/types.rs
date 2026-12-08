#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrundyTable {
    pub values: Vec<usize>,
    pub wins: Vec<bool>,
}

pub const MODULE_TAG: &str = "grundy_subtraction_rs_d67";
