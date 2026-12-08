#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolyPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PolyResult {
    pub vertices: Vec<PolyPoint>,
    pub inside: bool,
}

pub const MODULE_TAG: &str = "sutherland_hodgman_rs_d67";
