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

#[test]
fn detail_overlap_does_not_write_output_storage() {
    #[repr(align(16))]
    #[derive(Debug)]
    struct Aligned(Detail);
    let mut storage = Aligned(Detail::default());
    let base = &raw mut storage;
    let ptr = base.cast::<Detail>();
    let args = CoefficientIndexArgs {
        top: 1,
        l: 1,
        m: 0,
        out: Output {
            ptr: base.cast::<usize>(),
            len: 1,
        },
    };
    // SAFETY: Both pointers address live storage. The deliberate overlap must be rejected.
    let status = unsafe { rm_sht_coefficient_index(args, ptr) };
    assert_eq!(status, 1);
    assert_eq!(storage.0.kind, 0);
    assert_eq!(storage.0.argument, [0; 32]);
    assert_eq!(storage.0.reason, [0; 128]);
}
