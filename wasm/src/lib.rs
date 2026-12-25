//! WebAssembly exports with no wasm-bindgen. See wasm/js/README.md.
//!
//! The module has four exports: `rm_sht_alloc`, `rm_sht_free`, `rm_sht_call` and `rm_sht_count`.
//! A call gives a function number, the address of an argument struct in linear memory, and the
//! address of an error detail record. The struct has the layout of the C API on wasm32.
use ricemath_sht_capi::Detail;
use ricemath_sht_capi::f64_api::{
    rm_sht_analysis, rm_sht_analysis_u, rm_sht_apodised_cap, rm_sht_apodised_cap_spectrum,
    rm_sht_bin_matrix, rm_sht_bin_spectrum, rm_sht_clebsch_gordan, rm_sht_coefficient_index,
    rm_sht_decouple, rm_sht_decouple_u, rm_sht_divergence, rm_sht_equal_area_pixels,
    rm_sht_equal_area_rings, rm_sht_gaunt, rm_sht_gauss_legendre_rings, rm_sht_gaussian_smooth,
    rm_sht_gaussian_smooth_u, rm_sht_gradient_field, rm_sht_grid_scratch_len,
    rm_sht_inverse_laplacian, rm_sht_inverse_laplacian_u, rm_sht_laplacian, rm_sht_laplacian_u,
    rm_sht_legendre_column, rm_sht_legendre_value, rm_sht_mask_coupling, rm_sht_polar,
    rm_sht_power_spectrum, rm_sht_power_spectrum_u, rm_sht_ring_weights, rm_sht_rotate,
    rm_sht_rotate_u, rm_sht_spin_analysis, rm_sht_spin_analysis_refined, rm_sht_spin_analysis_u,
    rm_sht_spin_coefficient_index, rm_sht_spin_column, rm_sht_spin_scratch_len,
    rm_sht_spin_synthesis, rm_sht_spin_synthesis_u, rm_sht_spin_value, rm_sht_synthesis,
    rm_sht_synthesis_at, rm_sht_synthesis_u, rm_sht_vector_analysis, rm_sht_vector_synthesis,
    rm_sht_vertical_curl, rm_sht_wigner_3j, rm_sht_wigner_3j_all, rm_sht_wigner_3j_range,
    rm_sht_wigner_d,
};
extern crate alloc;
use alloc::alloc::{Layout, alloc_zeroed, dealloc};

/// Number of function numbers that `rm_sht_call` accepts.
pub const FUNCTION_COUNT: u32 = 51;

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
    ($function:ident, $args:ident, $a:ident, $d:ident) => {{
        // SAFETY: The caller made `args` with the layout of this struct, and `detail` has room
        // for a detail record. Both live in this module's memory.
        unsafe {
            $function(
                core::ptr::with_exposed_provenance::<ricemath_sht_capi::f64_api::$args>($a).read(),
                core::ptr::with_exposed_provenance_mut::<Detail>($d),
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
        0 => call!(
            rm_sht_gauss_legendre_rings,
            GaussLegendreRingsArgs,
            args,
            detail
        ),
        1 => call!(rm_sht_legendre_column, LegendreColumnArgs, args, detail),
        2 => call!(rm_sht_legendre_value, LegendreValueArgs, args, detail),
        3 => call!(rm_sht_ring_weights, RingWeightsArgs, args, detail),
        4 => call!(rm_sht_coefficient_index, CoefficientIndexArgs, args, detail),
        5 => call!(rm_sht_synthesis_at, SynthesisAtArgs, args, detail),
        6 => call!(rm_sht_synthesis, SynthesisArgs, args, detail),
        7 => call!(rm_sht_analysis, AnalysisArgs, args, detail),
        8 => call!(rm_sht_synthesis_u, SynthesisUArgs, args, detail),
        9 => call!(rm_sht_analysis_u, AnalysisUArgs, args, detail),
        10 => call!(rm_sht_wigner_d, WignerDArgs, args, detail),
        11 => call!(rm_sht_rotate, RotateArgs, args, detail),
        12 => call!(rm_sht_rotate_u, RotateUArgs, args, detail),
        13 => call!(rm_sht_power_spectrum, PowerSpectrumArgs, args, detail),
        14 => call!(rm_sht_power_spectrum_u, PowerSpectrumUArgs, args, detail),
        15 => call!(rm_sht_spin_column, SpinColumnArgs, args, detail),
        16 => call!(rm_sht_spin_value, SpinValueArgs, args, detail),
        17 => call!(rm_sht_equal_area_rings, EqualAreaRingsArgs, args, detail),
        18 => call!(rm_sht_spin_scratch_len, SpinScratchLenArgs, args, detail),
        19 => call!(rm_sht_equal_area_pixels, EqualAreaPixelsArgs, args, detail),
        20 => call!(
            rm_sht_spin_coefficient_index,
            SpinCoefficientIndexArgs,
            args,
            detail
        ),
        21 => call!(rm_sht_spin_synthesis, SpinSynthesisArgs, args, detail),
        22 => call!(rm_sht_spin_analysis, SpinAnalysisArgs, args, detail),
        23 => call!(
            rm_sht_spin_analysis_refined,
            SpinAnalysisRefinedArgs,
            args,
            detail
        ),
        24 => call!(rm_sht_spin_synthesis_u, SpinSynthesisUArgs, args, detail),
        25 => call!(rm_sht_spin_analysis_u, SpinAnalysisUArgs, args, detail),
        26 => call!(rm_sht_polar, PolarArgs, args, detail),
        27 => call!(rm_sht_grid_scratch_len, GridScratchLenArgs, args, detail),
        28 => call!(rm_sht_gradient_field, GradientFieldArgs, args, detail),
        29 => call!(rm_sht_divergence, DivergenceArgs, args, detail),
        30 => call!(rm_sht_vertical_curl, VerticalCurlArgs, args, detail),
        31 => call!(rm_sht_laplacian, LaplacianArgs, args, detail),
        32 => call!(rm_sht_inverse_laplacian, InverseLaplacianArgs, args, detail),
        33 => call!(rm_sht_gaussian_smooth, GaussianSmoothArgs, args, detail),
        34 => call!(rm_sht_laplacian_u, LaplacianUArgs, args, detail),
        35 => call!(
            rm_sht_inverse_laplacian_u,
            InverseLaplacianUArgs,
            args,
            detail
        ),
        36 => call!(rm_sht_gaussian_smooth_u, GaussianSmoothUArgs, args, detail),
        37 => call!(rm_sht_wigner_3j, Wigner3jArgs, args, detail),
        38 => call!(rm_sht_wigner_3j_range, Wigner3jRangeArgs, args, detail),
        39 => call!(rm_sht_wigner_3j_all, Wigner3jAllArgs, args, detail),
        40 => call!(rm_sht_clebsch_gordan, ClebschGordanArgs, args, detail),
        41 => call!(rm_sht_gaunt, GauntArgs, args, detail),
        42 => call!(rm_sht_mask_coupling, MaskCouplingArgs, args, detail),
        43 => call!(rm_sht_bin_matrix, BinMatrixArgs, args, detail),
        44 => call!(rm_sht_bin_spectrum, BinSpectrumArgs, args, detail),
        45 => call!(rm_sht_decouple, DecoupleArgs, args, detail),
        46 => call!(rm_sht_decouple_u, DecoupleUArgs, args, detail),
        47 => call!(rm_sht_apodised_cap, ApodisedCapArgs, args, detail),
        48 => call!(
            rm_sht_apodised_cap_spectrum,
            ApodisedCapSpectrumArgs,
            args,
            detail
        ),
        49 => call!(rm_sht_vector_synthesis, VectorSynthesisArgs, args, detail),
        50 => call!(rm_sht_vector_analysis, VectorAnalysisArgs, args, detail),
        _ => 1,
    }
}
