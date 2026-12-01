pub const KARATSUBA_BASE: u32 = 1_000_000_000;
pub const KARATSUBA_THRESHOLD: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigUint {
    pub digits: Vec<u32>,
}

pub const MODULE_TAG: &str = "karatsuba_bigint_mul_rs_d64";
