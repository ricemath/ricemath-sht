//! Vector kernels of the Legendre recurrence: several rings advance together.
//!
//! Each lane does what the one-ring code in `legendre.rs` does, with the same operations in the
//! same order and no fused multiply-add, so the bits are the same. A processor without a kernel
//! uses the one-ring code.

use crate::legendre::unscale;
use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_arch = "x86_64")]
mod avx2;
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod neon;

/// Number of rings that one kernel call advances.
#[cfg(target_arch = "aarch64")]
pub(crate) const LANES: usize = 2;
/// Number of rings that one kernel call advances.
#[cfg(not(target_arch = "aarch64"))]
pub(crate) const LANES: usize = 4;

/// Set by tests to compare with the one-ring code.
static OFF: AtomicBool = AtomicBool::new(false);

/// Switch the vector kernels off (`true`) or on (`false`). For tests that compare the bits with
/// the one-ring code.
#[doc(hidden)]
pub fn set_simd_off(off: bool) {
    OFF.store(off, Ordering::Relaxed);
}

/// True when a kernel exists on this processor and is not switched off.
pub(crate) fn available() -> bool {
    if OFF.load(Ordering::Relaxed) {
        return false;
    }
    #[cfg(target_arch = "x86_64")]
    {
        avx2::detected()
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        true
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    {
        false
    }
}

/// Give the value of each lane as the one-ring code does: `cur * 2^(256 e)` for `e <= 0`.
fn finish(cur: [f64; LANES], e: [f64; LANES]) -> [f64; LANES] {
    let mut out = cur;
    for (o, (c, k)) in out.iter_mut().zip(cur.iter().zip(e.iter())) {
        *o = unscale(*c, *k);
    }
    out
}

/// Run the recurrence for `count` degrees of `LANES` rings. `starts` and `xs` hold `LANES` items.
/// `coef(i)` gives the two coefficients of step `i`. `sink(i, values)` gets the lane values of
/// degree `i`. Call it only when [`available`] is true.
pub(crate) fn run_group(
    count: usize,
    starts: &[(f64, f64)],
    xs: &[f64],
    coef: impl Fn(usize) -> (f64, f64),
    sink: impl FnMut(usize, &[f64]),
) {
    #[cfg(target_arch = "x86_64")]
    avx2::run(count, starts, xs, coef, sink);
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    neon::run(count, starts, xs, coef, sink);
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    {
        let _ = (count, starts, xs, coef, sink);
    }
}
