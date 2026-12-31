//! The C number forms follow the shared index.
#[test]
fn index_forms_have_exports_or_documented_reasons() {
    let index = include_str!("../../docs/number-forms.tsv");
    let header = include_str!("../include/ricemath_sht.h");
    for line in index.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if fields[column] != "-" {
                assert!(
                    header.contains(&format!("rm_sht_{}_{suffix}(", fields[1])),
                    "{} {suffix}",
                    fields[1]
                );
            }
        }
    }
}

#[test]
fn lossy_integers_and_invalid_ratios_leave_output_unchanged() {
    use ricemath_sht_capi::{Detail, Output, Ratio, number_forms::*};
    let mut out = [17.0];
    let mut detail = Detail::default();
    for x in [
        Ratio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        Ratio {
            num: 9_007_199_254_740_993,
            den: -1,
        },
        Ratio { num: 1, den: 0 },
    ] {
        let args = LegendreValueRatioArgs {
            m: 0,
            degree: 0,
            x,
            out: Output {
                ptr: out.as_mut_ptr(),
                len: 1,
            },
        };
        // SAFETY: The output and detail buffers are live and disjoint.
        assert_eq!(
            // SAFETY: Buffers are live, initialized, and disjoint.
            unsafe { rm_sht_legendre_value_ratio(args, &raw mut detail) },
            1
        );
        assert_eq!(out, [17.0]);
        assert_eq!(&detail.argument[..1], b"x");
    }
    let args = LegendreValueI64Args {
        m: 0,
        degree: 0,
        x: 9_007_199_254_740_993,
        out: Output {
            ptr: out.as_mut_ptr(),
            len: 1,
        },
    };
    // SAFETY: The output and detail buffers are live and disjoint.
    assert_eq!(
        // SAFETY: Buffers are live, initialized, and disjoint.
        unsafe { rm_sht_legendre_value_i64(args, &raw mut detail) },
        1
    );
    assert_eq!(out, [17.0]);
}

#[test]
fn ratio_signs_extremes_and_f32_range() {
    use ricemath_sht_capi::{Output, Ratio, f32_api, number_forms::*};
    let mut out = [0.0];
    for x in [
        Ratio { num: 0, den: -7 },
        Ratio {
            num: i64::MIN,
            den: i64::MIN,
        },
        Ratio {
            num: i64::MAX,
            den: i64::MAX,
        },
    ] {
        let args = LegendreValueRatioArgs {
            m: 0,
            degree: 0,
            x,
            out: Output {
                ptr: out.as_mut_ptr(),
                len: 1,
            },
        };
        // SAFETY: The output buffer is live, initialized, and exclusive.
        assert_eq!(
            // SAFETY: Buffers are live, initialized, and disjoint.
            unsafe { rm_sht_legendre_value_ratio(args, core::ptr::null_mut()) },
            0
        );
        assert_eq!(out, [ricemath_sht::legendre_value(0, 0, 0.0).unwrap()]);
    }
    let mut single = [17.0_f32];
    let args = f32_api::LegendreValueArgs {
        m: 0,
        degree: 1,
        x: f32::INFINITY,
        out: Output {
            ptr: single.as_mut_ptr(),
            len: 1,
        },
    };
    // SAFETY: The output buffer is live, initialized, and exclusive.
    assert_ne!(
        // SAFETY: Buffers are live, initialized, and disjoint.
        unsafe { f32_api::rm_sht_legendre_value_f32(args, core::ptr::null_mut()) },
        0
    );
    assert_eq!(single, [17.0]);
    assert!(f64::from(f32::MAX) < f64::MAX);
}

#[test]
fn ratio_boundary_rejects_overlap_before_reporting_conversion_error() {
    use ricemath_sht_capi::{Detail, Output, Ratio, number_forms::*};
    let mut detail = Detail::default();
    let args = LegendreValueRatioArgs {
        m: 0,
        degree: 0,
        x: Ratio { num: 1, den: 0 },
        out: Output {
            ptr: (&raw mut detail).cast(),
            len: 1,
        },
    };
    // SAFETY: The overlap is rejected before any buffer is accessed.
    let status = unsafe { rm_sht_legendre_value_ratio(args, &raw mut detail) };
    assert_eq!(status, 1);
    assert_eq!(detail.kind, 0);
    let args = LegendreValueRatioArgs {
        out: Output {
            ptr: core::ptr::null_mut(),
            len: 1,
        },
        ..args
    };
    // SAFETY: The null output is rejected before dereference; detail is live.
    let status = unsafe { rm_sht_legendre_value_ratio(args, &raw mut detail) };
    assert_eq!(status, 4);
    assert_eq!(detail.kind, 4);
}
