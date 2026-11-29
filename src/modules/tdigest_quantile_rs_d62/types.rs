#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Centroid {
    pub mean: f64,
    pub weight: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DigestSummary {
    pub count: i64,
    pub bins: usize,
}

pub const MODULE_TAG: &str = "tdigest_quantile_rs_d62";
