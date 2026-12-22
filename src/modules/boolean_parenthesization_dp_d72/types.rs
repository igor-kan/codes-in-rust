#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParenthesizationResult {
    pub true_count: u64,
    pub false_count: u64,
    pub total_count: u64,
}

pub const MODULE_TAG: &str = "boolean_parenthesization_dp_d72";
