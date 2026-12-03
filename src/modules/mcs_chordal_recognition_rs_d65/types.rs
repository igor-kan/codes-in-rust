#[derive(Clone, Copy, Debug)]
pub struct ChordalEdge {
    pub u: usize,
    pub v: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordalReport {
    pub order: Vec<usize>,
    pub is_chordal: bool,
    pub max_clique: usize,
}

pub const MODULE_TAG: &str = "mcs_chordal_recognition_rs_d65";
