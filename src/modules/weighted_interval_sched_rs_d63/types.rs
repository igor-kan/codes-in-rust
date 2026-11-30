#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i64,
    pub end: i64,
    pub weight: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub total_weight: i64,
    pub chosen: Vec<usize>,
}

pub const MODULE_TAG: &str = "weighted_interval_sched_rs_d63";
