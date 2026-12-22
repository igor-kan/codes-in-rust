#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriangulationResult {
    pub cost: i64,
    pub triangles: usize,
}

pub const MODULE_TAG: &str = "polygon_triangulation_dp_d72";
