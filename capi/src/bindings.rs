//! Shared boundary implementation for both scalar types.
macro_rules! boundary {
    ($module:ident, $name:ident, $args:ident, $function:item) => {
        #[doc = concat!("C boundary for `", stringify!($name), "`. See docs/c-api.md for units and buffers.")]
        /// Returns zero on success. Errors leave result buffers unchanged.
        /// # Errors
        /// Status 1: input, 2: length, 3: overflow, 4: null, 5: internal failure.
        /// # Safety
        /// Buffers must be live, initialized, and sized as declared. Mutable buffers must be exclusive.
        /// The optional detail pointer must be writable.
        #[doc = concat!("# Examples\n```\nuse ricemath_sht_capi::{", stringify!($module),
            "::{", stringify!($name), ", ", stringify!($args), "}, Detail};\n",
            "let _export: unsafe extern \"C\" fn(", stringify!($args),
            ", *mut Detail) -> i32 = ", stringify!($name), ";\n```")]
        #[unsafe(no_mangle)]
        $function
    };
}

macro_rules! bindings {
    (
        $module:ident,
        $real:ty,
        $rm_sht_gauss_legendre_rings:ident,
        $rm_sht_legendre_column:ident,
        $rm_sht_legendre_value:ident,
        $rm_sht_ring_weights:ident,
        $rm_sht_coefficient_index:ident,
        $rm_sht_synthesis_at:ident,
        $rm_sht_synthesis:ident,
        $rm_sht_analysis:ident,
        $rm_sht_synthesis_u:ident,
        $rm_sht_analysis_u:ident,
        $rm_sht_wigner_d:ident,
        $rm_sht_rotate:ident,
        $rm_sht_rotate_u:ident,
        $rm_sht_power_spectrum:ident,
        $rm_sht_power_spectrum_u:ident,
        $rm_sht_spin_column:ident,
        $rm_sht_spin_value:ident,
        $rm_sht_equal_area_rings:ident,
        $rm_sht_spin_scratch_len:ident,
        $rm_sht_equal_area_pixels:ident,
        $rm_sht_spin_coefficient_index:ident,
        $rm_sht_spin_synthesis:ident,
        $rm_sht_spin_analysis:ident,
        $rm_sht_spin_analysis_refined:ident,
        $rm_sht_spin_synthesis_u:ident,
        $rm_sht_spin_analysis_u:ident,
        $rm_sht_polar:ident,
        $rm_sht_grid_scratch_len:ident
    ) => {
        use crate::{Detail, Fault, Grid, Input, Output, disjoint, finish, region, report_pointer};
        use ricemath_sht::{Complex, ComplexVariance, Polar};
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct GaussLegendreRingsArgs {
            /// The Rust argument `cosines`. See docs/c-api.md.
            pub cosines: Output<$real>,
            /// The Rust argument `weights`. See docs/c-api.md.
            pub weights: Output<$real>,
        }
        boundary! { $module, $rm_sht_gauss_legendre_rings, GaussLegendreRingsArgs,
        pub unsafe extern "C" fn $rm_sht_gauss_legendre_rings(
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct LegendreColumnArgs {
            /// The Rust argument `m`. See docs/c-api.md.
            pub m: usize,
            /// The Rust argument `cosine`. See docs/c-api.md.
            pub cosine: $real,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_legendre_column, LegendreColumnArgs,
        pub unsafe extern "C" fn $rm_sht_legendre_column(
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
            pub x: $real,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_legendre_value, LegendreValueArgs,
        pub unsafe extern "C" fn $rm_sht_legendre_value(
            args: LegendreValueArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
                let r_out = region(args.out.ptr, args.out.len, "out", true)?;
                if args.out.len != 1 {
                    return Err(Fault::length("out", 1, args.out.len));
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct RingWeightsArgs {
            /// The Rust argument `rings`. See docs/c-api.md.
            pub rings: Grid,
            /// The Rust argument `cosines`. See docs/c-api.md.
            pub cosines: Output<$real>,
            /// The Rust argument `weights`. See docs/c-api.md.
            pub weights: Output<$real>,
        }
        boundary! { $module, $rm_sht_ring_weights, RingWeightsArgs,
        pub unsafe extern "C" fn $rm_sht_ring_weights(args: RingWeightsArgs, detail: *mut Detail) -> i32 {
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
        boundary! { $module, $rm_sht_coefficient_index, CoefficientIndexArgs,
        pub unsafe extern "C" fn $rm_sht_coefficient_index(
            args: CoefficientIndexArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
                let r_out = region(args.out.ptr, args.out.len, "out", true)?;
                if args.out.len != 1 {
                    return Err(Fault::length("out", 1, args.out.len));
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct SynthesisAtArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Input<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `longitude`. See docs/c-api.md.
            pub longitude: $real,
            /// The Rust argument `cosine`. See docs/c-api.md.
            pub cosine: $real,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_synthesis_at, SynthesisAtArgs,
        pub unsafe extern "C" fn $rm_sht_synthesis_at(args: SynthesisAtArgs, detail: *mut Detail) -> i32 {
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
                    return Err(Fault::length("out", 1, args.out.len));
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct SynthesisArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Input<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `grid`. See docs/c-api.md.
            pub grid: Grid,
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Output<$real>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_synthesis, SynthesisArgs,
        pub unsafe extern "C" fn $rm_sht_synthesis(args: SynthesisArgs, detail: *mut Detail) -> i32 {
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct AnalysisArgs {
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Input<$real>,
            /// The Rust argument `grid`. See docs/c-api.md.
            pub grid: Grid,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_analysis, AnalysisArgs,
        pub unsafe extern "C" fn $rm_sht_analysis(args: AnalysisArgs, detail: *mut Detail) -> i32 {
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct SynthesisUArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Input<Complex<$real>>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `grid`. See docs/c-api.md.
            pub grid: Grid,
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Output<$real>,
            /// The Rust argument `uncertainty`. See docs/c-api.md.
            pub uncertainty: Output<$real>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_synthesis_u, SynthesisUArgs,
        pub unsafe extern "C" fn $rm_sht_synthesis_u(args: SynthesisUArgs, detail: *mut Detail) -> i32 {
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct AnalysisUArgs {
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Input<$real>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `grid`. See docs/c-api.md.
            pub grid: Grid,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `variance`. See docs/c-api.md.
            pub variance: Output<ComplexVariance<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_analysis_u, AnalysisUArgs,
        pub unsafe extern "C" fn $rm_sht_analysis_u(args: AnalysisUArgs, detail: *mut Detail) -> i32 {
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct WignerDArgs {
            /// The Rust argument `l`. See docs/c-api.md.
            pub l: usize,
            /// The Rust argument `beta`. See docs/c-api.md.
            pub beta: $real,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_wigner_d, WignerDArgs,
        pub unsafe extern "C" fn $rm_sht_wigner_d(args: WignerDArgs, detail: *mut Detail) -> i32 {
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct RotateArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `alpha`. See docs/c-api.md.
            pub alpha: $real,
            /// The Rust argument `beta`. See docs/c-api.md.
            pub beta: $real,
            /// The Rust argument `gamma`. See docs/c-api.md.
            pub gamma: $real,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_rotate, RotateArgs,
        pub unsafe extern "C" fn $rm_sht_rotate(args: RotateArgs, detail: *mut Detail) -> i32 {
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct RotateUArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `alpha`. See docs/c-api.md.
            pub alpha: $real,
            /// The Rust argument `beta`. See docs/c-api.md.
            pub beta: $real,
            /// The Rust argument `gamma`. See docs/c-api.md.
            pub gamma: $real,
            /// The Rust argument `uncertainty`. See docs/c-api.md.
            pub uncertainty: Output<ComplexVariance<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_rotate_u, RotateUArgs,
        pub unsafe extern "C" fn $rm_sht_rotate_u(args: RotateUArgs, detail: *mut Detail) -> i32 {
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct PowerSpectrumArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Input<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_power_spectrum, PowerSpectrumArgs,
        pub unsafe extern "C" fn $rm_sht_power_spectrum(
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct PowerSpectrumUArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Input<Complex<$real>>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
            /// The Rust argument `uncertainty`. See docs/c-api.md.
            pub uncertainty: Output<$real>,
            /// The Rust argument `noise_bias`. See docs/c-api.md.
            pub noise_bias: Output<$real>,
        }
        boundary! { $module, $rm_sht_power_spectrum_u, PowerSpectrumUArgs,
        pub unsafe extern "C" fn $rm_sht_power_spectrum_u(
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
            pub theta: $real,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_spin_column, SpinColumnArgs,
        pub unsafe extern "C" fn $rm_sht_spin_column(args: SpinColumnArgs, detail: *mut Detail) -> i32 {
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
            pub theta: $real,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_spin_value, SpinValueArgs,
        pub unsafe extern "C" fn $rm_sht_spin_value(args: SpinValueArgs, detail: *mut Detail) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
                let r_out = region(args.out.ptr, args.out.len, "out", true)?;
                if args.out.len != 1 {
                    return Err(Fault::length("out", 1, args.out.len));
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct EqualAreaRingsArgs {
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_equal_area_rings, EqualAreaRingsArgs,
        pub unsafe extern "C" fn $rm_sht_equal_area_rings(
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
        boundary! { $module, $rm_sht_spin_scratch_len, SpinScratchLenArgs,
        pub unsafe extern "C" fn $rm_sht_spin_scratch_len(
            args: SpinScratchLenArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
                let r_out = region(args.out.ptr, args.out.len, "out", true)?;
                if args.out.len != 1 {
                    return Err(Fault::length("out", 1, args.out.len));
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
        boundary! { $module, $rm_sht_equal_area_pixels, EqualAreaPixelsArgs,
        pub unsafe extern "C" fn $rm_sht_equal_area_pixels(
            args: EqualAreaPixelsArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
                let r_out = region(args.out.ptr, args.out.len, "out", true)?;
                if args.out.len != 1 {
                    return Err(Fault::length("out", 1, args.out.len));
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
        boundary! { $module, $rm_sht_spin_coefficient_index, SpinCoefficientIndexArgs,
        pub unsafe extern "C" fn $rm_sht_spin_coefficient_index(
            args: SpinCoefficientIndexArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
                let r_out = region(args.out.ptr, args.out.len, "out", true)?;
                if args.out.len != 1 {
                    return Err(Fault::length("out", 1, args.out.len));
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct SpinSynthesisArgs {
            /// The Rust argument `spin`. See docs/c-api.md.
            pub spin: i32,
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Input<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_spin_synthesis, SpinSynthesisArgs,
        pub unsafe extern "C" fn $rm_sht_spin_synthesis(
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct SpinAnalysisArgs {
            /// The Rust argument `spin`. See docs/c-api.md.
            pub spin: i32,
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Input<Complex<$real>>,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_spin_analysis, SpinAnalysisArgs,
        pub unsafe extern "C" fn $rm_sht_spin_analysis(args: SpinAnalysisArgs, detail: *mut Detail) -> i32 {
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct SpinAnalysisRefinedArgs {
            /// The Rust argument `spin`. See docs/c-api.md.
            pub spin: i32,
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Input<Complex<$real>>,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `iterations`. See docs/c-api.md.
            pub iterations: usize,
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `residual`. See docs/c-api.md.
            pub residual: Output<Complex<$real>>,
            /// The Rust argument `delta`. See docs/c-api.md.
            pub delta: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_spin_analysis_refined, SpinAnalysisRefinedArgs,
        pub unsafe extern "C" fn $rm_sht_spin_analysis_refined(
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct SpinSynthesisUArgs {
            /// The Rust argument `spin`. See docs/c-api.md.
            pub spin: i32,
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Input<Complex<$real>>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Output<Complex<$real>>,
            /// The Rust argument `variance`. See docs/c-api.md.
            pub variance: Output<ComplexVariance<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_spin_synthesis_u, SpinSynthesisUArgs,
        pub unsafe extern "C" fn $rm_sht_spin_synthesis_u(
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct SpinAnalysisUArgs {
            /// The Rust argument `spin`. See docs/c-api.md.
            pub spin: i32,
            /// The Rust argument `map`. See docs/c-api.md.
            pub map: Input<Complex<$real>>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `variance`. See docs/c-api.md.
            pub variance: Output<ComplexVariance<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_spin_analysis_u, SpinAnalysisUArgs,
        pub unsafe extern "C" fn $rm_sht_spin_analysis_u(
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
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct PolarArgs {
            /// The Rust argument `value`. See docs/c-api.md.
            pub value: Complex<$real>,
            /// The Rust argument `variance`. See docs/c-api.md.
            pub variance: ComplexVariance<$real>,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<Polar<$real>>,
        }
        boundary! { $module, $rm_sht_polar, PolarArgs,
        pub unsafe extern "C" fn $rm_sht_polar(args: PolarArgs, detail: *mut Detail) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
                let r_out = region(args.out.ptr, args.out.len, "out", true)?;
                if args.out.len != 1 {
                    return Err(Fault::length("out", 1, args.out.len));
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
        boundary! { $module, $rm_sht_grid_scratch_len, GridScratchLenArgs,
        pub unsafe extern "C" fn $rm_sht_grid_scratch_len(
            args: GridScratchLenArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let detail_region = region(detail, usize::from(!detail.is_null()), "detail", true)?;
                let r_out = region(args.out.ptr, args.out.len, "out", true)?;
                if args.out.len != 1 {
                    return Err(Fault::length("out", 1, args.out.len));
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
        }
    };
}
pub(crate) use bindings;
