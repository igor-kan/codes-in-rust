#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimilarityScore {
    pub jaro: f64,
    pub winkler: f64,
}

pub const MODULE_TAG: &str = "jaro_winkler_rs_d68";
