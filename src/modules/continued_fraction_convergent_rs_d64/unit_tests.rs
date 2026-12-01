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
fn test_unit_continued_fraction_convergent_rs_d64() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let terms = crate::core::to_continued_fraction(415, 93).unwrap();
    assert_eq!(terms, vec![4, 2, 6, 7]);
    let convs = crate::core::convergents(&terms).unwrap();
    assert_eq!(convs.len(), 4);
    assert_eq!((convs[0].numerator, convs[0].denominator), (4, 1));
    assert_eq!((convs[1].numerator, convs[1].denominator), (9, 2));
    assert_eq!((convs[2].numerator, convs[2].denominator), (58, 13));
    assert_eq!((convs[3].numerator, convs[3].denominator), (415, 93));
    let negative = crate::core::to_continued_fraction(-3, 2).unwrap();
    assert_eq!(negative, vec![-2, 2]);
    assert_eq!(crate::core::evaluate(&negative).unwrap(), crate::types::Convergent { numerator: -3, denominator: 2 });
    assert!(crate::core::to_continued_fraction(1, 0).is_err());
    assert!(crate::core::convergents(&[1, 0]).is_err());
    assert!(crate::invariants::ensure(true).is_ok());
}
