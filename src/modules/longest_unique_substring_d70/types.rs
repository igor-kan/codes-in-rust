#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UniqueWindow {
    pub start: usize,
    pub length: usize,
}

pub const MODULE_TAG: &str = "longest_unique_substring_d70";
