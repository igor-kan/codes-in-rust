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
fn test_prop_continued_fraction_convergent_rs_d64() {
    assert_eq!(crate::concurrent::parallel_acc(&[1, 2], &[3, 4]), 10);
    let mut seed: u64 = 0x1234_abcd_5678_ef01;
    for _ in 0..24 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let numerator = (seed % 2001) as i64 - 1000;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let denominator = 1 + (seed % 1000) as i64;
        let terms = crate::core::to_continued_fraction(numerator, denominator).unwrap();
        assert!(!terms.is_empty());
        for (index, &term) in terms.iter().enumerate() {
            if index > 0 {
                assert!(term >= 1);
            }
        }
        let convs = crate::core::convergents(&terms).unwrap();
        let last = convs.last().unwrap();
        assert_eq!(last.numerator * denominator as i128, numerator as i128 * last.denominator);
        for window in convs.windows(2) {
            let det = window[1].numerator * window[0].denominator - window[0].numerator * window[1].denominator;
            assert!(det == 1 || det == -1);
        }
        let evaluated = crate::core::evaluate(&terms).unwrap();
        assert_eq!(evaluated, *last);
    }
}
