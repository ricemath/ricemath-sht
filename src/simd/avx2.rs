//! AVX2 kernel: four rings of `f64`.
#![expect(unsafe_code, reason = "one call of a function with the avx2 target feature")]

use super::{LANES, finish};
use crate::legendre::{LIMIT, SMALL};
use core::arch::x86_64::{
    __m256d, _CMP_EQ_OQ, _CMP_GT_OQ, _CMP_LT_OQ, _mm_cvtsd_f64, _mm_unpackhi_pd, _mm256_add_pd,
    _mm256_and_pd, _mm256_andnot_pd, _mm256_blendv_pd, _mm256_cmp_pd, _mm256_extractf128_pd,
    _mm256_movemask_pd, _mm256_mul_pd, _mm256_set_pd, _mm256_set1_pd, _mm256_setzero_pd,
    _mm256_sub_pd,
};

/// True when the processor has AVX2.
pub(super) fn detected() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        cfg!(target_feature = "avx2")
    }
}

/// The four lanes of a vector, lane 0 first.
#[target_feature(enable = "avx2")]
fn lanes(v: __m256d) -> [f64; LANES] {
    let lo = _mm256_extractf128_pd::<0>(v);
    let hi = _mm256_extractf128_pd::<1>(v);
    [
        _mm_cvtsd_f64(lo),
        _mm_cvtsd_f64(_mm_unpackhi_pd(lo, lo)),
        _mm_cvtsd_f64(hi),
        _mm_cvtsd_f64(_mm_unpackhi_pd(hi, hi)),
    ]
}

/// The kernel body with the AVX2 feature on.
#[target_feature(enable = "avx2")]
fn run_avx2(
    count: usize,
    starts: &[(f64, f64)],
    xs: &[f64],
    coef: impl Fn(usize) -> (f64, f64),
    mut sink: impl FnMut(usize, &[f64]),
) {
    let at = |s: &[(f64, f64)], i: usize| s.get(i).copied().unwrap_or((0.0, 0.0));
    let xat = |i: usize| xs.get(i).copied().unwrap_or(0.0);
    let mut cur = _mm256_set_pd(at(starts, 3).0, at(starts, 2).0, at(starts, 1).0, at(starts, 0).0);
    let mut e = _mm256_set_pd(at(starts, 3).1, at(starts, 2).1, at(starts, 1).1, at(starts, 0).1);
    let x = _mm256_set_pd(xat(3), xat(2), xat(1), xat(0));
    let mut prev = _mm256_setzero_pd();
    let zero = _mm256_setzero_pd();
    let sign = _mm256_set1_pd(-0.0);
    let limit = _mm256_set1_pd(LIMIT);
    let small = _mm256_set1_pd(SMALL);
    let one = _mm256_set1_pd(1.0);
    for i in 0..count {
        let values = if _mm256_movemask_pd(_mm256_cmp_pd::<_CMP_EQ_OQ>(e, zero)) == 0xF {
            lanes(cur)
        } else {
            finish(lanes(cur), lanes(e))
        };
        sink(i, &values);
        if i + 1 < count {
            let (a, b) = coef(i);
            let (a, b) = (_mm256_set1_pd(a), _mm256_set1_pd(b));
            let next = _mm256_mul_pd(a, _mm256_sub_pd(_mm256_mul_pd(x, cur), _mm256_mul_pd(b, prev)));
            prev = cur;
            cur = next;
            let mask = _mm256_and_pd(
                _mm256_cmp_pd::<_CMP_LT_OQ>(e, zero),
                _mm256_cmp_pd::<_CMP_GT_OQ>(_mm256_andnot_pd(sign, cur), limit),
            );
            cur = _mm256_blendv_pd(cur, _mm256_mul_pd(cur, small), mask);
            prev = _mm256_blendv_pd(prev, _mm256_mul_pd(prev, small), mask);
            e = _mm256_add_pd(e, _mm256_and_pd(mask, one));
        }
    }
}

/// Run the kernel. The caller has checked `detected()`.
pub(super) fn run(
    count: usize,
    starts: &[(f64, f64)],
    xs: &[f64],
    coef: impl Fn(usize) -> (f64, f64),
    sink: impl FnMut(usize, &[f64]),
) {
    // SAFETY: `available()` found AVX2 before the caller came here, so the instructions exist.
    unsafe { run_avx2(count, starts, xs, coef, sink) }
}
