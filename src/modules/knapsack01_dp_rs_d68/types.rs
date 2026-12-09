#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnapsackPlan {
    pub value: i64,
    pub weight: i64,
    pub chosen: Vec<usize>,
}

pub const MODULE_TAG: &str = "knapsack01_dp_rs_d68";
