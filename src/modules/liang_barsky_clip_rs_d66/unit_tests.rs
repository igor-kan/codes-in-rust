#![allow(dead_code)]
mod types;
mod errors;
mod interface;
mod core;
mod validation;
mod fast_path;
mod concurrent;
mod invariants;

#[test]
fn test_unit_liang_barsky_clip_rs_d66() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    use crate::core::liang_barsky_clip;
    use crate::types::ClipPoint;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let interior = liang_barsky_clip(
        0.0, 0.0, 10.0, 10.0,
        ClipPoint { x: 2.0, y: 3.0 },
        ClipPoint { x: 8.0, y: 9.0 },
    )
    .expect("interior");
    assert!(near(interior.start.x, 2.0) && near(interior.start.y, 3.0));
    assert!(near(interior.end.x, 8.0) && near(interior.end.y, 9.0));
    let crossing = liang_barsky_clip(
        0.0, 0.0, 10.0, 10.0,
        ClipPoint { x: -5.0, y: 5.0 },
        ClipPoint { x: 15.0, y: 5.0 },
    )
    .expect("crossing");
    assert!(near(crossing.start.x, 0.0) && near(crossing.end.x, 10.0) && near(crossing.start.y, 5.0));
    let diagonal = liang_barsky_clip(
        0.0, 0.0, 10.0, 10.0,
        ClipPoint { x: -1.0, y: -1.0 },
        ClipPoint { x: 11.0, y: 11.0 },
    )
    .expect("diagonal");
    assert!(near(diagonal.start.x, 0.0) && near(diagonal.start.y, 0.0));
    assert!(near(diagonal.end.x, 10.0) && near(diagonal.end.y, 10.0));
    let vertical = liang_barsky_clip(
        0.0, 0.0, 10.0, 10.0,
        ClipPoint { x: 5.0, y: -5.0 },
        ClipPoint { x: 5.0, y: 15.0 },
    )
    .expect("vertical");
    assert!(near(vertical.start.y, 0.0) && near(vertical.end.y, 10.0));
    let outside = liang_barsky_clip(
        0.0, 0.0, 10.0, 10.0,
        ClipPoint { x: -10.0, y: -10.0 },
        ClipPoint { x: -5.0, y: -5.0 },
    );
    assert!(outside.is_none());
    let point_outside = liang_barsky_clip(
        0.0, 0.0, 10.0, 10.0,
        ClipPoint { x: 20.0, y: 5.0 },
        ClipPoint { x: 20.0, y: 5.0 },
    );
    assert!(point_outside.is_none());
    let point = liang_barsky_clip(
        0.0, 0.0, 10.0, 10.0,
        ClipPoint { x: 4.0, y: 4.0 },
        ClipPoint { x: 4.0, y: 4.0 },
    )
    .expect("point");
    assert!(near(point.start.x, 4.0) && near(point.end.y, 4.0));
    let inverted = liang_barsky_clip(
        5.0, 0.0, 2.0, 10.0,
        ClipPoint { x: 1.0, y: 1.0 },
        ClipPoint { x: 3.0, y: 3.0 },
    );
    assert!(inverted.is_none());
    assert!(crate::invariants::ensure(true).is_ok());
}
