#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BernoulliNbModel {
    pub classes: Vec<i32>,
    pub class_counts: Vec<usize>,
    pub feature_counts: Vec<Vec<usize>>,
    pub feature_count: usize,
}

pub const MODULE_TAG: &str = "naive_bayes_bernoulli_d73";
