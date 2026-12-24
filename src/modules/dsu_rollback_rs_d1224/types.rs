#[derive(Clone, Copy, Debug)]
pub struct UndoOp {
    pub child: usize,
    pub root: usize,
    pub prev_rank: usize,
}

pub const MODULE_TAG: &str = "dsu_rollback_rs_d1224";
