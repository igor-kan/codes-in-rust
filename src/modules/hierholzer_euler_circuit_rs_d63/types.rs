#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectedEdge {
    pub from: usize,
    pub to: usize,
}

pub const MODULE_TAG: &str = "hierholzer_euler_circuit_rs_d63";
