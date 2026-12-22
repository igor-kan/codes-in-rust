#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimaxResult {
    pub value: i64,
    pub visited: usize,
    pub pruned: usize,
}

pub const MODULE_TAG: &str = "alpha_beta_minimax_d72";
