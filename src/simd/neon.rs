//! NEON kernel: two rings of `f64`.

use super::{LANES, finish};
use crate::legendre::{LIMIT, SMALL};
use core::arch::aarch64::{
    float64x2_t, vabsq_f64, vaddq_f64, vandq_u64, vbslq_f64, vcgtq_f64, vceqq_f64, vcltq_f64,
    vdupq_n_f64, vgetq_lane_f64, vgetq_lane_u64, vmulq_f64, vreinterpretq_f64_u64,
    vreinterpretq_u64_f64, vsetq_lane_f64, vsubq_f64,
};

/// The lanes of a vector.
fn lanes(v: float64x2_t) -> [f64; LANES] {
    [vgetq_lane_f64::<0>(v), vgetq_lane_f64::<1>(v)]
}

/// A vector from two lane values.
fn pair(a: f64, b: f64) -> float64x2_t {
    vsetq_lane_f64::<1>(b, vdupq_n_f64(a))
}

/// Run the kernel for two rings.
pub(super) fn run(
    count: usize,
    starts: &[(f64, f64)],
    xs: &[f64],
    coef: impl Fn(usize) -> (f64, f64),
    mut sink: impl FnMut(usize, &[f64]),
) {
    let at = |i: usize| starts.get(i).copied().unwrap_or((0.0, 0.0));
    let xat = |i: usize| xs.get(i).copied().unwrap_or(0.0);
    let mut cur = pair(at(0).0, at(1).0);
    let mut e = pair(at(0).1, at(1).1);
    let x = pair(xat(0), xat(1));
    let mut prev = vdupq_n_f64(0.0);
    let zero = vdupq_n_f64(0.0);
    let limit = vdupq_n_f64(LIMIT);
    let small = vdupq_n_f64(SMALL);
    let one = vreinterpretq_u64_f64(vdupq_n_f64(1.0));
    for i in 0..count {
        let same = vceqq_f64(e, zero);
        let values = if vgetq_lane_u64::<0>(same) != 0 && vgetq_lane_u64::<1>(same) != 0 {
            lanes(cur)
        } else {
            finish(lanes(cur), lanes(e))
        };
        sink(i, &values);
        if i + 1 < count {
            let (a, b) = coef(i);
            let (a, b) = (vdupq_n_f64(a), vdupq_n_f64(b));
            let next = vmulq_f64(a, vsubq_f64(vmulq_f64(x, cur), vmulq_f64(b, prev)));
            prev = cur;
            cur = next;
            let mask = vandq_u64(
                vcltq_f64(e, zero),
                vcgtq_f64(vabsq_f64(cur), limit),
            );
            cur = vbslq_f64(mask, vmulq_f64(cur, small), cur);
            prev = vbslq_f64(mask, vmulq_f64(prev, small), prev);
            e = vaddq_f64(e, vreinterpretq_f64_u64(vandq_u64(mask, one)));
        }
    }
}
