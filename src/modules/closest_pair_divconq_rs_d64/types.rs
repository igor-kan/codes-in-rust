#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClosestPair {
    pub distance_sq: i128,
    pub first: usize,
    pub second: usize,
}

pub const MODULE_TAG: &str = "closest_pair_divconq_rs_d64";
