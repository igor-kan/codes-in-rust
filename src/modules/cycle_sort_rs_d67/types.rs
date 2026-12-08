#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortStats {
    pub writes: usize,
    pub cycles: usize,
}

pub const MODULE_TAG: &str = "cycle_sort_rs_d67";
