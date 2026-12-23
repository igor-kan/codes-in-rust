#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BucketSortStats {
    pub sorted: Vec<i64>,
    pub bucket_count: usize,
}

pub const MODULE_TAG: &str = "bucket_sort_uniform_d73";
