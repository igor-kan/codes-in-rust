#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotientTable {
    pub phi: Vec<u64>,
}

pub const MODULE_TAG: &str = "totient_sieve_rs_d68";
