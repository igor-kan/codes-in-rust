#[derive(Clone, Debug, PartialEq)]
pub struct HitsResult {
    pub hubs: Vec<f64>,
    pub authorities: Vec<f64>,
    pub iterations: usize,
}

pub const MODULE_TAG: &str = "hits_hub_authority_d73";
