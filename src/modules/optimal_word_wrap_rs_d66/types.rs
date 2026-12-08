#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrapResult {
    pub cost: i64,
    pub breaks: Vec<usize>,
}

pub const MODULE_TAG: &str = "optimal_word_wrap_rs_d66";
