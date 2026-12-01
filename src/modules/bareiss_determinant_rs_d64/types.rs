#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntMatrix {
    pub size: usize,
    pub entries: Vec<i64>,
}

pub const MODULE_TAG: &str = "bareiss_determinant_rs_d64";
