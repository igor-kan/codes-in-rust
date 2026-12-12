#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoinChangeResult {
    pub coins: usize,
    pub feasible: bool,
}

pub const MODULE_TAG: &str = "min_coin_change_dp_d70";
