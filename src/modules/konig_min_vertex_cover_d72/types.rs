#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VertexCoverResult {
    pub cover_left: Vec<bool>,
    pub cover_right: Vec<bool>,
    pub size: usize,
}

pub const MODULE_TAG: &str = "konig_min_vertex_cover_d72";
