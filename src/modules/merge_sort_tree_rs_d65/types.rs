#[derive(Clone, Debug)]
pub struct MergeSortTree {
    pub n: usize,
    pub size: usize,
    pub(crate) tree: Vec<Vec<i64>>,
}

pub const MODULE_TAG: &str = "merge_sort_tree_rs_d65";
