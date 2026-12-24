#[derive(Clone, Copy, Debug)]
pub struct GraphEdge {
    pub u: usize,
    pub v: usize,
    pub w: i64,
}

pub const MODULE_TAG: &str = "boruvka_mst_rs_d1224";
