#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pm1Result {
    pub factor: Option<u64>,
    pub steps: u32,
}

pub const MODULE_TAG: &str = "pollard_pm1_factor_d72";
