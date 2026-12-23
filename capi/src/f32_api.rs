//! C exports. Generated from the Rust signatures.
use crate::{Detail, Fault, Grid, Input, Output, disjoint, finish, region, report_pointer};
use ricemath_sht::{Complex, ComplexVariance, Polar};
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GaussLegendreRingsArgs {
    /// The Rust argument `cosines`. See docs/c-api.md.
    pub cosines: Output<f32>,
    /// The Rust argument `weights`. See docs/c-api.md.
    pub weights: Output<f32>,
}
/// C boundary for `ricemath_sht::gauss_legendre_rings`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{GaussLegendreRingsArgs, rm_sht_gauss_legendre_rings_f32};
/// let args = GaussLegendreRingsArgs {
///     cosines: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     weights: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_gauss_legendre_rings_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_gauss_legendre_rings_f32(
    args: GaussLegendreRingsArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(args.cosines.ptr, args.cosines.len, "cosines", true),
            region(args.weights.ptr, args.weights.len, "weights", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_cosines = region(args.cosines.ptr, args.cosines.len, "cosines", true)?;
        let r_weights = region(args.weights.ptr, args.weights.len, "weights", true)?;
        disjoint(&[detail_region, r_cosines, r_weights])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let cosines = unsafe { args.cosines.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let weights = unsafe { args.weights.slice_mut() };
        ricemath_sht::gauss_legendre_rings(cosines, weights).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LegendreColumnArgs {
    /// The Rust argument `m`. See docs/c-api.md.
    pub m: usize,
    /// The Rust argument `cosine`. See docs/c-api.md.
    pub cosine: f32,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
}
/// C boundary for `ricemath_sht::legendre_column`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{LegendreColumnArgs, rm_sht_legendre_column_f32};
/// let args = LegendreColumnArgs {
///     m: 0,
///     cosine: 0.0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_legendre_column_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_legendre_column_f32(
    args: LegendreColumnArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        disjoint(&[detail_region, r_out])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let out = unsafe { args.out.slice_mut() };
        ricemath_sht::legendre_column(args.m, args.cosine, out).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LegendreValueArgs {
    /// The Rust argument `m`. See docs/c-api.md.
    pub m: usize,
    /// The Rust argument `degree`. See docs/c-api.md.
    pub degree: usize,
    /// The Rust argument `x`. See docs/c-api.md.
    pub x: f32,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
}
/// C boundary for `ricemath_sht::legendre_value`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{LegendreValueArgs, rm_sht_legendre_value_f32};
/// let args = LegendreValueArgs {
///     m: 0,
///     degree: 0,
///     x: 0.0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_legendre_value_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_legendre_value_f32(
    args: LegendreValueArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_out])?;
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value =
            ricemath_sht::legendre_value(args.m, args.degree, args.x).map_err(Fault::from)?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RingWeightsArgs {
    /// The Rust argument `rings`. See docs/c-api.md.
    pub rings: Grid,
    /// The Rust argument `cosines`. See docs/c-api.md.
    pub cosines: Output<f32>,
    /// The Rust argument `weights`. See docs/c-api.md.
    pub weights: Output<f32>,
}
/// C boundary for `ricemath_sht::ring_weights`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{RingWeightsArgs, rm_sht_ring_weights_f32};
/// let args = RingWeightsArgs {
///     rings: ricemath_sht_capi::Grid { kind: 0, count: 1, longitudes: 1 },
///     cosines: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     weights: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_ring_weights_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_ring_weights_f32(
    args: RingWeightsArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(args.cosines.ptr, args.cosines.len, "cosines", true),
            region(args.weights.ptr, args.weights.len, "weights", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_cosines = region(args.cosines.ptr, args.cosines.len, "cosines", true)?;
        let r_weights = region(args.weights.ptr, args.weights.len, "weights", true)?;
        disjoint(&[detail_region, r_cosines, r_weights])?;
        let rings = args.rings.convert()?.rings;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let cosines = unsafe { args.cosines.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let weights = unsafe { args.weights.slice_mut() };
        ricemath_sht::ring_weights(rings, cosines, weights).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CoefficientIndexArgs {
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `l`. See docs/c-api.md.
    pub l: usize,
    /// The Rust argument `m`. See docs/c-api.md.
    pub m: usize,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<usize>,
}
/// C boundary for `ricemath_sht::coefficient_index`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{CoefficientIndexArgs, rm_sht_coefficient_index_f32};
/// let args = CoefficientIndexArgs {
///     top: 0,
///     l: 0,
///     m: 0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_coefficient_index_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_coefficient_index_f32(
    args: CoefficientIndexArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_out])?;
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value =
            ricemath_sht::coefficient_index(args.top, args.l, args.m).map_err(Fault::from)?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SynthesisAtArgs {
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Input<Complex<f32>>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `longitude`. See docs/c-api.md.
    pub longitude: f32,
    /// The Rust argument `cosine`. See docs/c-api.md.
    pub cosine: f32,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
}
/// C boundary for `ricemath_sht::synthesis_at`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SynthesisAtArgs, rm_sht_synthesis_at_f32};
/// let args = SynthesisAtArgs {
///     coefficients: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     top: 0,
///     longitude: 0.0,
///     cosine: 0.0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_synthesis_at_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_synthesis_at_f32(
    args: SynthesisAtArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                false,
            ),
            region(args.out.ptr, args.out.len, "out", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            false,
        )?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_coefficients, r_out])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice() };
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value = ricemath_sht::synthesis_at(coefficients, args.top, args.longitude, args.cosine)
            .map_err(Fault::from)?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SynthesisArgs {
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Input<Complex<f32>>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `grid`. See docs/c-api.md.
    pub grid: Grid,
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Output<f32>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::synthesis`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SynthesisArgs, rm_sht_synthesis_f32};
/// let args = SynthesisArgs {
///     coefficients: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     top: 0,
///     grid: ricemath_sht_capi::Grid { kind: 0, count: 1, longitudes: 1 },
///     map: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_synthesis_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_synthesis_f32(args: SynthesisArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                false,
            ),
            region(args.map.ptr, args.map.len, "map", true),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            false,
        )?;
        let r_map = region(args.map.ptr, args.map.len, "map", true)?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[detail_region, r_coefficients, r_map, r_scratch])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice() };
        let grid = args.grid.convert()?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::synthesis(coefficients, args.top, grid, map, scratch).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AnalysisArgs {
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Input<f32>,
    /// The Rust argument `grid`. See docs/c-api.md.
    pub grid: Grid,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Output<Complex<f32>>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::analysis`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{AnalysisArgs, rm_sht_analysis_f32};
/// let args = AnalysisArgs {
///     map: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     grid: ricemath_sht_capi::Grid { kind: 0, count: 1, longitudes: 1 },
///     top: 0,
///     coefficients: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_analysis_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_analysis_f32(args: AnalysisArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(args.map.ptr, args.map.len, "map", false),
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                true,
            ),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_map = region(args.map.ptr, args.map.len, "map", false)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            true,
        )?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[detail_region, r_map, r_coefficients, r_scratch])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice() };
        let grid = args.grid.convert()?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::analysis(map, grid, args.top, coefficients, scratch).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SynthesisUArgs {
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Input<Complex<f32>>,
    /// The Rust argument `std_dev`. See docs/c-api.md.
    pub std_dev: Input<f32>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `grid`. See docs/c-api.md.
    pub grid: Grid,
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Output<f32>,
    /// The Rust argument `uncertainty`. See docs/c-api.md.
    pub uncertainty: Output<f32>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::synthesis_u`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SynthesisUArgs, rm_sht_synthesis_u_f32};
/// let args = SynthesisUArgs {
///     coefficients: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     std_dev: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     top: 0,
///     grid: ricemath_sht_capi::Grid { kind: 0, count: 1, longitudes: 1 },
///     map: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     uncertainty: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_synthesis_u_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_synthesis_u_f32(args: SynthesisUArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                false,
            ),
            region(args.std_dev.ptr, args.std_dev.len, "std_dev", false),
            region(args.map.ptr, args.map.len, "map", true),
            region(
                args.uncertainty.ptr,
                args.uncertainty.len,
                "uncertainty",
                true,
            ),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            false,
        )?;
        let r_std_dev = region(args.std_dev.ptr, args.std_dev.len, "std_dev", false)?;
        let r_map = region(args.map.ptr, args.map.len, "map", true)?;
        let r_uncertainty = region(
            args.uncertainty.ptr,
            args.uncertainty.len,
            "uncertainty",
            true,
        )?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[
            detail_region,
            r_coefficients,
            r_std_dev,
            r_map,
            r_uncertainty,
            r_scratch,
        ])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let std_dev = unsafe { args.std_dev.slice() };
        let grid = args.grid.convert()?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let uncertainty = unsafe { args.uncertainty.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::synthesis_u(
            coefficients,
            std_dev,
            args.top,
            grid,
            map,
            uncertainty,
            scratch,
        )
        .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AnalysisUArgs {
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Input<f32>,
    /// The Rust argument `std_dev`. See docs/c-api.md.
    pub std_dev: Input<f32>,
    /// The Rust argument `grid`. See docs/c-api.md.
    pub grid: Grid,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Output<Complex<f32>>,
    /// The Rust argument `variance`. See docs/c-api.md.
    pub variance: Output<ComplexVariance<f32>>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::analysis_u`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{AnalysisUArgs, rm_sht_analysis_u_f32};
/// let args = AnalysisUArgs {
///     map: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     std_dev: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     grid: ricemath_sht_capi::Grid { kind: 0, count: 1, longitudes: 1 },
///     top: 0,
///     coefficients: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     variance: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_analysis_u_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_analysis_u_f32(args: AnalysisUArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(args.map.ptr, args.map.len, "map", false),
            region(args.std_dev.ptr, args.std_dev.len, "std_dev", false),
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                true,
            ),
            region(args.variance.ptr, args.variance.len, "variance", true),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_map = region(args.map.ptr, args.map.len, "map", false)?;
        let r_std_dev = region(args.std_dev.ptr, args.std_dev.len, "std_dev", false)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            true,
        )?;
        let r_variance = region(args.variance.ptr, args.variance.len, "variance", true)?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[
            detail_region,
            r_map,
            r_std_dev,
            r_coefficients,
            r_variance,
            r_scratch,
        ])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let std_dev = unsafe { args.std_dev.slice() };
        let grid = args.grid.convert()?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let variance = unsafe { args.variance.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::analysis_u(
            map,
            std_dev,
            grid,
            args.top,
            coefficients,
            variance,
            scratch,
        )
        .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WignerDArgs {
    /// The Rust argument `l`. See docs/c-api.md.
    pub l: usize,
    /// The Rust argument `beta`. See docs/c-api.md.
    pub beta: f32,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
}
/// C boundary for `ricemath_sht::wigner_d`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{WignerDArgs, rm_sht_wigner_d_f32};
/// let args = WignerDArgs {
///     l: 0,
///     beta: 0.0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_wigner_d_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_wigner_d_f32(args: WignerDArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        disjoint(&[detail_region, r_out])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let out = unsafe { args.out.slice_mut() };
        ricemath_sht::wigner_d(args.l, args.beta, out).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RotateArgs {
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Output<Complex<f32>>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `alpha`. See docs/c-api.md.
    pub alpha: f32,
    /// The Rust argument `beta`. See docs/c-api.md.
    pub beta: f32,
    /// The Rust argument `gamma`. See docs/c-api.md.
    pub gamma: f32,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::rotate`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{RotateArgs, rm_sht_rotate_f32};
/// let args = RotateArgs {
///     coefficients: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     top: 0,
///     alpha: 0.0,
///     beta: 0.0,
///     gamma: 0.0,
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_rotate_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_rotate_f32(args: RotateArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                true,
            ),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            true,
        )?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[detail_region, r_coefficients, r_scratch])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::rotate(
            coefficients,
            args.top,
            args.alpha,
            args.beta,
            args.gamma,
            scratch,
        )
        .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RotateUArgs {
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Output<Complex<f32>>,
    /// The Rust argument `std_dev`. See docs/c-api.md.
    pub std_dev: Input<f32>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `alpha`. See docs/c-api.md.
    pub alpha: f32,
    /// The Rust argument `beta`. See docs/c-api.md.
    pub beta: f32,
    /// The Rust argument `gamma`. See docs/c-api.md.
    pub gamma: f32,
    /// The Rust argument `uncertainty`. See docs/c-api.md.
    pub uncertainty: Output<ComplexVariance<f32>>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::rotate_u`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{RotateUArgs, rm_sht_rotate_u_f32};
/// let args = RotateUArgs {
///     coefficients: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     std_dev: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     top: 0,
///     alpha: 0.0,
///     beta: 0.0,
///     gamma: 0.0,
///     uncertainty: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_rotate_u_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_rotate_u_f32(args: RotateUArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                true,
            ),
            region(args.std_dev.ptr, args.std_dev.len, "std_dev", false),
            region(
                args.uncertainty.ptr,
                args.uncertainty.len,
                "uncertainty",
                true,
            ),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            true,
        )?;
        let r_std_dev = region(args.std_dev.ptr, args.std_dev.len, "std_dev", false)?;
        let r_uncertainty = region(
            args.uncertainty.ptr,
            args.uncertainty.len,
            "uncertainty",
            true,
        )?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[
            detail_region,
            r_coefficients,
            r_std_dev,
            r_uncertainty,
            r_scratch,
        ])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let std_dev = unsafe { args.std_dev.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let uncertainty = unsafe { args.uncertainty.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::rotate_u(
            coefficients,
            std_dev,
            args.top,
            args.alpha,
            args.beta,
            args.gamma,
            uncertainty,
            scratch,
        )
        .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PowerSpectrumArgs {
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Input<Complex<f32>>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
}
/// C boundary for `ricemath_sht::power_spectrum`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{PowerSpectrumArgs, rm_sht_power_spectrum_f32};
/// let args = PowerSpectrumArgs {
///     coefficients: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     top: 0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_power_spectrum_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_power_spectrum_f32(
    args: PowerSpectrumArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                false,
            ),
            region(args.out.ptr, args.out.len, "out", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            false,
        )?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        disjoint(&[detail_region, r_coefficients, r_out])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let out = unsafe { args.out.slice_mut() };
        ricemath_sht::power_spectrum(coefficients, args.top, out).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PowerSpectrumUArgs {
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Input<Complex<f32>>,
    /// The Rust argument `std_dev`. See docs/c-api.md.
    pub std_dev: Input<f32>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
    /// The Rust argument `uncertainty`. See docs/c-api.md.
    pub uncertainty: Output<f32>,
    /// The Rust argument `noise_bias`. See docs/c-api.md.
    pub noise_bias: Output<f32>,
}
/// C boundary for `ricemath_sht::power_spectrum_u`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{PowerSpectrumUArgs, rm_sht_power_spectrum_u_f32};
/// let args = PowerSpectrumUArgs {
///     coefficients: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     std_dev: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     top: 0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     uncertainty: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     noise_bias: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_power_spectrum_u_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_power_spectrum_u_f32(
    args: PowerSpectrumUArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                false,
            ),
            region(args.std_dev.ptr, args.std_dev.len, "std_dev", false),
            region(args.out.ptr, args.out.len, "out", true),
            region(
                args.uncertainty.ptr,
                args.uncertainty.len,
                "uncertainty",
                true,
            ),
            region(args.noise_bias.ptr, args.noise_bias.len, "noise_bias", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            false,
        )?;
        let r_std_dev = region(args.std_dev.ptr, args.std_dev.len, "std_dev", false)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        let r_uncertainty = region(
            args.uncertainty.ptr,
            args.uncertainty.len,
            "uncertainty",
            true,
        )?;
        let r_noise_bias = region(args.noise_bias.ptr, args.noise_bias.len, "noise_bias", true)?;
        disjoint(&[
            detail_region,
            r_coefficients,
            r_std_dev,
            r_out,
            r_uncertainty,
            r_noise_bias,
        ])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let std_dev = unsafe { args.std_dev.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let out = unsafe { args.out.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let uncertainty = unsafe { args.uncertainty.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let noise_bias = unsafe { args.noise_bias.slice_mut() };
        ricemath_sht::power_spectrum_u(
            coefficients,
            std_dev,
            args.top,
            out,
            uncertainty,
            noise_bias,
        )
        .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinColumnArgs {
    /// The Rust argument `spin`. See docs/c-api.md.
    pub spin: i32,
    /// The Rust argument `m`. See docs/c-api.md.
    pub m: i32,
    /// The Rust argument `theta`. See docs/c-api.md.
    pub theta: f32,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
}
/// C boundary for `ricemath_sht::spin_column`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinColumnArgs, rm_sht_spin_column_f32};
/// let args = SpinColumnArgs {
///     spin: 0,
///     m: 0,
///     theta: 0.0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_column_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_column_f32(args: SpinColumnArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        disjoint(&[detail_region, r_out])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let out = unsafe { args.out.slice_mut() };
        ricemath_sht::spin_column(args.spin, args.m, args.theta, out).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinValueArgs {
    /// The Rust argument `spin`. See docs/c-api.md.
    pub spin: i32,
    /// The Rust argument `m`. See docs/c-api.md.
    pub m: i32,
    /// The Rust argument `degree`. See docs/c-api.md.
    pub degree: usize,
    /// The Rust argument `theta`. See docs/c-api.md.
    pub theta: f32,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
}
/// C boundary for `ricemath_sht::spin_value`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinValueArgs, rm_sht_spin_value_f32};
/// let args = SpinValueArgs {
///     spin: 0,
///     m: 0,
///     degree: 0,
///     theta: 0.0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_value_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_value_f32(args: SpinValueArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_out])?;
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value = ricemath_sht::spin_value(args.spin, args.m, args.degree, args.theta)
            .map_err(Fault::from)?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EqualAreaRingsArgs {
    /// The Rust argument `n_side`. See docs/c-api.md.
    pub n_side: usize,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<f32>,
}
/// C boundary for `ricemath_sht::equal_area_rings`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{EqualAreaRingsArgs, rm_sht_equal_area_rings_f32};
/// let args = EqualAreaRingsArgs {
///     n_side: 0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_equal_area_rings_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_equal_area_rings_f32(
    args: EqualAreaRingsArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        disjoint(&[detail_region, r_out])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let out = unsafe { args.out.slice_mut() };
        ricemath_sht::equal_area_rings(args.n_side, out).map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinScratchLenArgs {
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<usize>,
}
/// C boundary for `ricemath_sht::spin_scratch_len`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinScratchLenArgs, rm_sht_spin_scratch_len_f32};
/// let args = SpinScratchLenArgs {
///     top: 0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_scratch_len_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_scratch_len_f32(
    args: SpinScratchLenArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_out])?;
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value = args
            .top
            .checked_mul(5)
            .and_then(|n| n.checked_add(3))
            .ok_or(Fault::overflow("top"))?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EqualAreaPixelsArgs {
    /// The Rust argument `n_side`. See docs/c-api.md.
    pub n_side: usize,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<usize>,
}
/// C boundary for `ricemath_sht::equal_area_pixels`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{EqualAreaPixelsArgs, rm_sht_equal_area_pixels_f32};
/// let args = EqualAreaPixelsArgs {
///     n_side: 0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_equal_area_pixels_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_equal_area_pixels_f32(
    args: EqualAreaPixelsArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_out])?;
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value = ricemath_sht::equal_area_pixels(args.n_side).map_err(Fault::from)?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinCoefficientIndexArgs {
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `l`. See docs/c-api.md.
    pub l: usize,
    /// The Rust argument `m`. See docs/c-api.md.
    pub m: i32,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<usize>,
}
/// C boundary for `ricemath_sht::spin_coefficient_index`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinCoefficientIndexArgs, rm_sht_spin_coefficient_index_f32};
/// let args = SpinCoefficientIndexArgs {
///     top: 0,
///     l: 0,
///     m: 0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_coefficient_index_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_coefficient_index_f32(
    args: SpinCoefficientIndexArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_out])?;
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value =
            ricemath_sht::spin_coefficient_index(args.top, args.l, args.m).map_err(Fault::from)?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinSynthesisArgs {
    /// The Rust argument `spin`. See docs/c-api.md.
    pub spin: i32,
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Input<Complex<f32>>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `n_side`. See docs/c-api.md.
    pub n_side: usize,
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Output<Complex<f32>>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::spin_synthesis`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinSynthesisArgs, rm_sht_spin_synthesis_f32};
/// let args = SpinSynthesisArgs {
///     spin: 0,
///     coefficients: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     top: 0,
///     n_side: 0,
///     map: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_synthesis_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_synthesis_f32(
    args: SpinSynthesisArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                false,
            ),
            region(args.map.ptr, args.map.len, "map", true),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            false,
        )?;
        let r_map = region(args.map.ptr, args.map.len, "map", true)?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[detail_region, r_coefficients, r_map, r_scratch])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::spin_synthesis(args.spin, coefficients, args.top, args.n_side, map, scratch)
            .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinAnalysisArgs {
    /// The Rust argument `spin`. See docs/c-api.md.
    pub spin: i32,
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Input<Complex<f32>>,
    /// The Rust argument `n_side`. See docs/c-api.md.
    pub n_side: usize,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Output<Complex<f32>>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::spin_analysis`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinAnalysisArgs, rm_sht_spin_analysis_f32};
/// let args = SpinAnalysisArgs {
///     spin: 0,
///     map: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     n_side: 0,
///     top: 0,
///     coefficients: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_analysis_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_analysis_f32(
    args: SpinAnalysisArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(args.map.ptr, args.map.len, "map", false),
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                true,
            ),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_map = region(args.map.ptr, args.map.len, "map", false)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            true,
        )?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[detail_region, r_map, r_coefficients, r_scratch])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::spin_analysis(args.spin, map, args.n_side, args.top, coefficients, scratch)
            .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinAnalysisRefinedArgs {
    /// The Rust argument `spin`. See docs/c-api.md.
    pub spin: i32,
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Input<Complex<f32>>,
    /// The Rust argument `n_side`. See docs/c-api.md.
    pub n_side: usize,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `iterations`. See docs/c-api.md.
    pub iterations: usize,
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Output<Complex<f32>>,
    /// The Rust argument `residual`. See docs/c-api.md.
    pub residual: Output<Complex<f32>>,
    /// The Rust argument `delta`. See docs/c-api.md.
    pub delta: Output<Complex<f32>>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::spin_analysis_refined`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinAnalysisRefinedArgs, rm_sht_spin_analysis_refined_f32};
/// let args = SpinAnalysisRefinedArgs {
///     spin: 0,
///     map: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     n_side: 0,
///     top: 0,
///     iterations: 0,
///     coefficients: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     residual: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     delta: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_analysis_refined_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_analysis_refined_f32(
    args: SpinAnalysisRefinedArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(args.map.ptr, args.map.len, "map", false),
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                true,
            ),
            region(args.residual.ptr, args.residual.len, "residual", true),
            region(args.delta.ptr, args.delta.len, "delta", true),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_map = region(args.map.ptr, args.map.len, "map", false)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            true,
        )?;
        let r_residual = region(args.residual.ptr, args.residual.len, "residual", true)?;
        let r_delta = region(args.delta.ptr, args.delta.len, "delta", true)?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[
            detail_region,
            r_map,
            r_coefficients,
            r_residual,
            r_delta,
            r_scratch,
        ])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let residual = unsafe { args.residual.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let delta = unsafe { args.delta.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::spin_analysis_refined(
            args.spin,
            map,
            args.n_side,
            args.top,
            args.iterations,
            coefficients,
            ricemath_sht::RefineBuffers {
                residual,
                delta,
                scratch,
            },
        )
        .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinSynthesisUArgs {
    /// The Rust argument `spin`. See docs/c-api.md.
    pub spin: i32,
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Input<Complex<f32>>,
    /// The Rust argument `std_dev`. See docs/c-api.md.
    pub std_dev: Input<f32>,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `n_side`. See docs/c-api.md.
    pub n_side: usize,
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Output<Complex<f32>>,
    /// The Rust argument `variance`. See docs/c-api.md.
    pub variance: Output<ComplexVariance<f32>>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::spin_synthesis_u`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinSynthesisUArgs, rm_sht_spin_synthesis_u_f32};
/// let args = SpinSynthesisUArgs {
///     spin: 0,
///     coefficients: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     std_dev: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     top: 0,
///     n_side: 0,
///     map: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     variance: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_synthesis_u_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_synthesis_u_f32(
    args: SpinSynthesisUArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                false,
            ),
            region(args.std_dev.ptr, args.std_dev.len, "std_dev", false),
            region(args.map.ptr, args.map.len, "map", true),
            region(args.variance.ptr, args.variance.len, "variance", true),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            false,
        )?;
        let r_std_dev = region(args.std_dev.ptr, args.std_dev.len, "std_dev", false)?;
        let r_map = region(args.map.ptr, args.map.len, "map", true)?;
        let r_variance = region(args.variance.ptr, args.variance.len, "variance", true)?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[
            detail_region,
            r_coefficients,
            r_std_dev,
            r_map,
            r_variance,
            r_scratch,
        ])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let std_dev = unsafe { args.std_dev.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let variance = unsafe { args.variance.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::spin_synthesis_u(
            args.spin,
            coefficients,
            std_dev,
            args.top,
            args.n_side,
            map,
            variance,
            scratch,
        )
        .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SpinAnalysisUArgs {
    /// The Rust argument `spin`. See docs/c-api.md.
    pub spin: i32,
    /// The Rust argument `map`. See docs/c-api.md.
    pub map: Input<Complex<f32>>,
    /// The Rust argument `std_dev`. See docs/c-api.md.
    pub std_dev: Input<f32>,
    /// The Rust argument `n_side`. See docs/c-api.md.
    pub n_side: usize,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `coefficients`. See docs/c-api.md.
    pub coefficients: Output<Complex<f32>>,
    /// The Rust argument `variance`. See docs/c-api.md.
    pub variance: Output<ComplexVariance<f32>>,
    /// The Rust argument `scratch`. See docs/c-api.md.
    pub scratch: Output<f32>,
}
/// C boundary for `ricemath_sht::spin_analysis_u`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{SpinAnalysisUArgs, rm_sht_spin_analysis_u_f32};
/// let args = SpinAnalysisUArgs {
///     spin: 0,
///     map: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     std_dev: ricemath_sht_capi::Input { ptr: core::ptr::null(), len: 1 },
///     n_side: 0,
///     top: 0,
///     coefficients: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     variance: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
///     scratch: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_spin_analysis_u_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_spin_analysis_u_f32(
    args: SpinAnalysisUArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(
        detail,
        &[
            region(args.map.ptr, args.map.len, "map", false),
            region(args.std_dev.ptr, args.std_dev.len, "std_dev", false),
            region(
                args.coefficients.ptr,
                args.coefficients.len,
                "coefficients",
                true,
            ),
            region(args.variance.ptr, args.variance.len, "variance", true),
            region(args.scratch.ptr, args.scratch.len, "scratch", true),
        ],
    );
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_map = region(args.map.ptr, args.map.len, "map", false)?;
        let r_std_dev = region(args.std_dev.ptr, args.std_dev.len, "std_dev", false)?;
        let r_coefficients = region(
            args.coefficients.ptr,
            args.coefficients.len,
            "coefficients",
            true,
        )?;
        let r_variance = region(args.variance.ptr, args.variance.len, "variance", true)?;
        let r_scratch = region(args.scratch.ptr, args.scratch.len, "scratch", true)?;
        disjoint(&[
            detail_region,
            r_map,
            r_std_dev,
            r_coefficients,
            r_variance,
            r_scratch,
        ])?;
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let map = unsafe { args.map.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let std_dev = unsafe { args.std_dev.slice() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let coefficients = unsafe { args.coefficients.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let variance = unsafe { args.variance.slice_mut() };
        // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
        let scratch = unsafe { args.scratch.slice_mut() };
        ricemath_sht::spin_analysis_u(
            args.spin,
            map,
            std_dev,
            args.n_side,
            args.top,
            coefficients,
            variance,
            scratch,
        )
        .map_err(Fault::from)
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PolarArgs {
    /// The Rust argument `value`. See docs/c-api.md.
    pub value: Complex<f32>,
    /// The Rust argument `variance`. See docs/c-api.md.
    pub variance: ComplexVariance<f32>,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<Polar<f32>>,
}
/// C boundary for `ricemath_sht::polar`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{PolarArgs, rm_sht_polar_f32};
/// let args = PolarArgs {
///     value: ricemath_sht::Complex::new(0.0, 0.0),
///     variance: ricemath_sht::ComplexVariance::ZERO,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_polar_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_polar_f32(args: PolarArgs, detail: *mut Detail) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_out])?;
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value = ricemath_sht::polar(args.value, args.variance).map_err(Fault::from)?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
/// Arguments for the corresponding C export.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GridScratchLenArgs {
    /// The Rust argument `grid`. See docs/c-api.md.
    pub grid: Grid,
    /// The Rust argument `top`. See docs/c-api.md.
    pub top: usize,
    /// The Rust argument `out`. See docs/c-api.md.
    pub out: Output<usize>,
}
/// C boundary for `ricemath_sht::grid_scratch_len`.
/// Returns zero on success. Errors leave result buffers unchanged.
/// # Errors
/// Status 1 for invalid input, 2 for length, 3 for overflow, 4 for null, or 5 for internal failure.
/// # Examples
/// ```
/// use ricemath_sht_capi::f32_api::{GridScratchLenArgs, rm_sht_grid_scratch_len_f32};
/// let args = GridScratchLenArgs {
///     grid: ricemath_sht_capi::Grid { kind: 0, count: 1, longitudes: 1 },
///     top: 0,
///     out: ricemath_sht_capi::Output { ptr: core::ptr::null_mut(), len: 1 },
/// };
/// // SAFETY: Null buffers are rejected before references are formed.
/// assert_eq!(unsafe { rm_sht_grid_scratch_len_f32(args, core::ptr::null_mut()) }, 4);
/// ```
/// # Safety
/// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
/// The optional detail pointer must be writable. See docs/c-api.md for a complete C example.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sht_grid_scratch_len_f32(
    args: GridScratchLenArgs,
    detail: *mut Detail,
) -> i32 {
    let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
    let run = || -> Result<(), Fault> {
        let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
        let r_out = region(args.out.ptr, args.out.len, "out", true)?;
        if args.out.len != 1 {
            return Err(Fault::length("out"));
        }
        disjoint(&[detail_region, r_out])?;
        let grid = args.grid.convert()?;
        // SAFETY: The result buffer is valid and disjoint.
        let out = unsafe { args.out.slice_mut() };
        let value = grid.scratch_len(args.top).map_err(Fault::from)?;
        if let Some(slot) = out.first_mut() {
            *slot = value;
        }
        Ok(())
    };
    // SAFETY: The caller supplies the optional detail storage.
    unsafe { finish(run, report) }
}
