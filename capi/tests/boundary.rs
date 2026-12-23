//! C boundary error checks.
use ricemath_sht_capi::{Detail, Output, f64_api::*};

#[test]
fn null_output_is_reported_without_writes() {
    let mut detail = Detail::default();
    let args = LegendreValueArgs {
        m: 0,
        degree: 0,
        x: 0.0,
        out: Output {
            ptr: core::ptr::null_mut(),
            len: 1,
        },
    };
    // SAFETY: The null result is deliberate. The detail pointer is valid.
    let status = unsafe { rm_sht_legendre_value(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
}
