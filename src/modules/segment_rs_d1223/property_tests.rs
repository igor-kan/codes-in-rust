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
fn test_prop_segment_rs_d1223() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let fs = [
        crate::types::Affine { mul: 3, add: 1 },
        crate::types::Affine { mul: 2, add: 4 },
        crate::types::Affine { mul: 1, add: 7 },
    ];
    let st = crate::core::SegTreeAffine::new(&fs);
    let f = st.fold(0, 3);
    assert_eq!(f.mul * 2 + f.add, ((2 * 3 + 1) * 2 + 4) + 7);
}
