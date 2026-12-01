#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrtSolution {
    pub residue: i128,
    pub modulus: i128,
}

pub const MODULE_TAG: &str = "chinese_remainder_rs_d64";
