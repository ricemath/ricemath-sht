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

#[test]
fn invalid_rust_input_keeps_all_buffers() {
    let mut values = [7.0; 3];
    let mut work = [9.0; 64];
    let mut uncertainty = [8.0; 3];
    let coefficients = [ricemath_sht::Complex::new(1.0, 0.0)];
    let bad = [-1.0];
    let mut detail = Detail::default();
    let args = SynthesisUArgs {
        coefficients: ricemath_sht_capi::Input {
            ptr: coefficients.as_ptr(),
            len: 1,
        },
        std_dev: ricemath_sht_capi::Input {
            ptr: bad.as_ptr(),
            len: 1,
        },
        top: 0,
        grid: ricemath_sht_capi::Grid {
            kind: 0,
            count: 1,
            longitudes: 3,
        },
        map: Output {
            ptr: values.as_mut_ptr(),
            len: 3,
        },
        uncertainty: Output {
            ptr: uncertainty.as_mut_ptr(),
            len: 3,
        },
        scratch: Output {
            ptr: work.as_mut_ptr(),
            len: 64,
        },
    };
    // SAFETY: Buffers are initialized, live, and disjoint.
    assert_eq!(unsafe { rm_sht_synthesis_u(args, &raw mut detail) }, 1);
    assert_eq!(&detail.argument[..7], b"std_dev");
    assert_eq!(values.map(f64::to_bits), [7.0_f64.to_bits(); 3]);
    assert_eq!(uncertainty.map(f64::to_bits), [8.0_f64.to_bits(); 3]);
    assert_eq!(work.map(f64::to_bits), [9.0_f64.to_bits(); 64]);
}

#[test]
fn scalar_overflow_and_empty_scalar_outputs_are_errors() {
    let mut value = [123_usize];
    let mut detail = Detail::default();
    let args = SpinScratchLenArgs {
        top: usize::MAX,
        out: Output {
            ptr: value.as_mut_ptr(),
            len: 1,
        },
    };
    // SAFETY: The output buffer and detail storage are live and disjoint.
    assert_eq!(unsafe { rm_sht_spin_scratch_len(args, &raw mut detail) }, 3);
    assert_eq!(value, [123]);
    let args = SpinScratchLenArgs {
        top: 0,
        out: Output {
            ptr: core::ptr::null_mut(),
            len: 0,
        },
    };
    // SAFETY: An empty null buffer is accepted as storage, but rejected as a scalar result.
    assert_eq!(unsafe { rm_sht_spin_scratch_len(args, &raw mut detail) }, 2);
    assert_eq!(detail.kind, 2);
}

#[test]
fn length_detail_keeps_expected_and_found() {
    let mut detail = Detail::default();
    let mut out = [7.0_f64; 1];
    let mut weights = [0.0; 2];
    let args = GaussLegendreRingsArgs {
        cosines: Output {
            ptr: out.as_mut_ptr(),
            len: 1,
        },
        weights: Output {
            ptr: weights.as_mut_ptr(),
            len: 2,
        },
    };
    // SAFETY: The empty output and detail are live and disjoint.
    assert_eq!(
        unsafe { rm_sht_gauss_legendre_rings(args, &raw mut detail) },
        2
    );
    let reason = core::str::from_utf8(&detail.reason)
        .unwrap()
        .trim_end_matches('\0');
    assert_eq!(reason, "length 2, expected 1");
    assert_eq!(out, [7.0]);
}
