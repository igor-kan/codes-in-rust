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
fn test_unit_karatsuba_bigint_mul_rs_d64() {
    assert!(crate::validation::check_nonempty(&[1]).is_ok());
    let a = crate::core::from_decimal("123456789").unwrap();
    let b = crate::core::from_decimal("987654321").unwrap();
    let product = crate::core::multiply(&a, &b);
    assert_eq!(crate::core::to_decimal(&product), "121932631112635269");
    let max = crate::core::from_decimal("999999999").unwrap();
    assert_eq!(crate::core::to_decimal(&crate::core::multiply(&max, &max)), "999999998000000001");
    let long_a = crate::core::from_decimal("1234567890123456789012345678901234567890").unwrap();
    let long_b = crate::core::from_decimal("9876543210987654321098765432109876543210").unwrap();
    let fast = crate::core::multiply(&long_a, &long_b);
    let slow = crate::core::schoolbook(&long_a.digits, &long_b.digits);
    assert_eq!(fast.digits, slow);
    assert_eq!(crate::core::to_decimal(&product), crate::core::to_decimal(&crate::core::multiply(&b, &a)));
    assert!(crate::invariants::ensure(true).is_ok());
}
