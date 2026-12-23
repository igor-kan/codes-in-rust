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
fn test_unit_segment_rs_d1223() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let f1 = crate::types::Affine { mul: 2, add: 3 };
    let f2 = crate::types::Affine { mul: 5, add: 1 };
    let st = crate::core::SegTreeAffine::new(&[f1, f2]);
    let combined = st.fold(0, 2);
    assert_eq!(combined.mul * 1 + combined.add, 5 * (2 * 1 + 3) + 1);
    assert!(crate::invariants::ensure(true).is_ok());
}
