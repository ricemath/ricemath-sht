//! WebAssembly exports with no wasm-bindgen. See wasm/js/README.md.
//!
//! The module has four exports: `rm_sht_alloc`, `rm_sht_free`, `rm_sht_call` and `rm_sht_count`.
//! A call gives a function number, the address of an argument struct in linear memory, and the
//! address of an error detail record. The struct has the layout of the C API on wasm32.
use ricemath_sht_capi::Detail;
use ricemath_sht_capi::f64_api::*;
use std::alloc::{Layout, alloc_zeroed, dealloc};

/// Number of function numbers that `rm_sht_call` accepts.
pub const FUNCTION_COUNT: u32 = 28;

/// Size in bytes of the error detail record.
pub const DETAIL_SIZE: usize = size_of::<Detail>();

fn layout(size: usize) -> Option<Layout> {
    Layout::from_size_align(size.max(1), 8).ok()
}

/// Gives a zeroed block of `size` bytes, aligned to 8. Returns 0 when memory is out.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sht_alloc(size: usize) -> usize {
    let Some(layout) = layout(size) else {
        return 0;
    };
    // SAFETY: The layout size is not zero.
    let block = unsafe { alloc_zeroed(layout) };
    block.addr()
}

/// Gives back a block from `rm_sht_alloc`.
///
/// # Safety
/// `ptr` and `size` must be the values of one earlier `rm_sht_alloc` call, not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_free(ptr: usize, size: usize) {
    let Some(layout) = layout(size) else {
        return;
    };
    if ptr != 0 {
        // SAFETY: The caller got this block from `rm_sht_alloc` with the same size.
        unsafe { dealloc(core::ptr::without_provenance_mut(ptr), layout) };
    }
}

/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sht_count() -> u32 {
    FUNCTION_COUNT
}

macro_rules! call {
    ($function:ident, $args:ident) => {{
        // SAFETY: The caller made `args` with the layout of this struct, and `detail` has room
        // for a detail record. Both live in this module's memory.
        unsafe {
            $function(
                core::ptr::with_exposed_provenance::<ricemath_sht_capi::f64_api::$args>(args)
                    .read(),
                core::ptr::with_exposed_provenance_mut::<Detail>(detail),
            )
        }
    }};
}

/// Runs function number `id`. Returns the status of the C API: 0 is success.
/// An unknown number returns 1 and writes no detail.
///
/// # Safety
/// `args` must hold a live argument struct of the function with all its buffers, and `detail`
/// must hold a live record of `DETAIL_SIZE` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_call(id: u32, args: usize, detail: usize) -> i32 {
    match id {
        0 => call!(rm_sht_gauss_legendre_rings, GaussLegendreRingsArgs),
        1 => call!(rm_sht_legendre_column, LegendreColumnArgs),
        2 => call!(rm_sht_legendre_value, LegendreValueArgs),
        3 => call!(rm_sht_ring_weights, RingWeightsArgs),
        4 => call!(rm_sht_coefficient_index, CoefficientIndexArgs),
        5 => call!(rm_sht_synthesis_at, SynthesisAtArgs),
        6 => call!(rm_sht_synthesis, SynthesisArgs),
        7 => call!(rm_sht_analysis, AnalysisArgs),
        8 => call!(rm_sht_synthesis_u, SynthesisUArgs),
        9 => call!(rm_sht_analysis_u, AnalysisUArgs),
        10 => call!(rm_sht_wigner_d, WignerDArgs),
        11 => call!(rm_sht_rotate, RotateArgs),
        12 => call!(rm_sht_rotate_u, RotateUArgs),
        13 => call!(rm_sht_power_spectrum, PowerSpectrumArgs),
        14 => call!(rm_sht_power_spectrum_u, PowerSpectrumUArgs),
        15 => call!(rm_sht_spin_column, SpinColumnArgs),
        16 => call!(rm_sht_spin_value, SpinValueArgs),
        17 => call!(rm_sht_equal_area_rings, EqualAreaRingsArgs),
        18 => call!(rm_sht_spin_scratch_len, SpinScratchLenArgs),
        19 => call!(rm_sht_equal_area_pixels, EqualAreaPixelsArgs),
        20 => call!(rm_sht_spin_coefficient_index, SpinCoefficientIndexArgs),
        21 => call!(rm_sht_spin_synthesis, SpinSynthesisArgs),
        22 => call!(rm_sht_spin_analysis, SpinAnalysisArgs),
        23 => call!(rm_sht_spin_analysis_refined, SpinAnalysisRefinedArgs),
        24 => call!(rm_sht_spin_synthesis_u, SpinSynthesisUArgs),
        25 => call!(rm_sht_spin_analysis_u, SpinAnalysisUArgs),
        26 => call!(rm_sht_polar, PolarArgs),
        27 => call!(rm_sht_grid_scratch_len, GridScratchLenArgs),
        _ => 1,
    }
}
