//! Acceptance tests of the exact input numbers: `ExactNumber` and `Fraction`.

use ricemath_sht::{ExactNumber, Fraction};

#[test]
fn integer_2_53_plus_1_is_refused_as_f64() {
    // Given the integer 2^53 + 1, when it is changed to f64, then the result is None, not a rounded number.
    let x: i64 = (1 << 53) + 1;
    assert_eq!(x.to_f64(), None);
}

#[test]
fn pair_1_3_equals_fraction_1_3() {
    // Given the pair (1, 3) and the Fraction 1/3, when both are read, then they are equal.
    let pair: (i64, i64) = (1, 3);
    assert_eq!(pair.to_fraction(), Fraction::new(1, 3));
    assert!(pair.to_fraction().is_some());
}
