#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    pub features: Vec<u8>,
    pub label: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionTree {
    Leaf {
        label: u8,
        count: usize,
    },
    Node {
        feature: usize,
        default_label: u8,
        children: Vec<(u8, DecisionTree)>,
    },
}

pub const MODULE_TAG: &str = "id3_decision_tree_d73";
