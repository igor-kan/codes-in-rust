#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobSpec {
    pub deadline: i32,
    pub profit: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleResult {
    pub total_profit: i64,
    pub count: usize,
    pub slots: Vec<i64>,
}

pub const MODULE_TAG: &str = "job_sequencing_deadline_d71";
