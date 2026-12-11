#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermutationStep {
    pub changed: bool,
    pub values: Vec<i64>,
}

pub const MODULE_TAG: &str = "next_permutation_rs_d69";
