#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipSegment {
    pub start: ClipPoint,
    pub end: ClipPoint,
}

pub const MODULE_TAG: &str = "liang_barsky_clip_rs_d66";
