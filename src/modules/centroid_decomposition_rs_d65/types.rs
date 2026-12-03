#[derive(Clone, Copy, Debug)]
pub struct CentroidEdge {
    pub u: usize,
    pub v: usize,
}

#[derive(Clone, Debug)]
pub struct CentroidReport {
    pub centroid_parent: Vec<usize>,
    pub centroid_depth: Vec<usize>,
    pub pairs_within: u64,
}

pub const MODULE_TAG: &str = "centroid_decomposition_rs_d65";
