#[derive(Clone, Debug, PartialEq)]
pub struct Perceptron {
    pub weights: Vec<f64>,
    pub bias: f64,
    pub updates: usize,
}

pub const MODULE_TAG: &str = "perceptron_binary_classifier_d73";
