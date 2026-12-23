#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub start: Point,
    pub end: Point,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntersectionReport {
    pub intersects: bool,
    pub o1: i8,
    pub o2: i8,
    pub o3: i8,
    pub o4: i8,
}

pub const MODULE_TAG: &str = "line_segment_intersect_d73";
