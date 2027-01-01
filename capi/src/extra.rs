//! Exports for vector fields, Wigner symbols and masked skies. See docs/c-api.md.
//! The Rust functions take no callback, so no callback crosses the C boundary.
use crate::{Fault, Region, disjoint, region};

/// Work memory of the matrix functions is always double precision.
pub(crate) type Wide = f64;

pub(crate) fn put<T: Copy>(out: &mut [T], value: T) -> Result<(), Fault> {
    match out {
        [slot] => {
            *slot = value;
            Ok(())
        }
        _ => Err(Fault::length("out", 1, out.len())),
    }
}

/// Collects the buffer regions of one call for the overlap check.
pub(crate) struct Check(Vec<Region>);

impl Check {
    pub(crate) fn new<D>(detail: *mut D) -> Result<Self, Fault> {
        Ok(Self(vec![region(
            detail,
            usize::from(!detail.is_null()),
            "detail",
            true,
        )?]))
    }
    pub(crate) fn read<T>(
        &mut self,
        p: crate::Input<T>,
        name: &'static str,
    ) -> Result<crate::Input<T>, Fault> {
        self.0.push(region(p.ptr, p.len, name, false)?);
        Ok(p)
    }
    pub(crate) fn write<T>(
        &mut self,
        p: crate::Output<T>,
        name: &'static str,
    ) -> Result<crate::Output<T>, Fault> {
        self.0.push(region(p.ptr, p.len, name, true)?);
        Ok(p)
    }
    pub(crate) fn done(self) -> Result<(), Fault> {
        disjoint(&self.0)
    }
}

macro_rules! extra {
    ($module:ident, $real:ty,
        $rm_sht_vector_work_len:ident,
        $rm_sht_vector_synthesis:ident,
        $rm_sht_gradient_field:ident,
        $rm_sht_vector_analysis:ident,
        $rm_sht_divergence:ident,
        $rm_sht_vertical_curl:ident,
        $rm_sht_laplacian:ident,
        $rm_sht_inverse_laplacian:ident,
        $rm_sht_gaussian_smooth:ident,
        $rm_sht_laplacian_u:ident,
        $rm_sht_inverse_laplacian_u:ident,
        $rm_sht_gaussian_smooth_u:ident,
        $rm_sht_wigner_3j:ident,
        $rm_sht_wigner_3j_range:ident,
        $rm_sht_wigner_3j_all:ident,
        $rm_sht_clebsch_gordan:ident,
        $rm_sht_gaunt:ident,
        $rm_sht_mask_coupling:ident,
        $rm_sht_bin_matrix:ident,
        $rm_sht_bin_spectrum:ident,
        $rm_sht_decouple_work_len:ident,
        $rm_sht_decouple:ident,
        $rm_sht_decouple_u:ident,
        $rm_sht_apodised_cap:ident,
        $rm_sht_apodised_cap_work_len:ident,
        $rm_sht_apodised_cap_spectrum:ident
    ) => {
        use crate::extra::{Check, Wide, put};
        use ricemath_sht::{VectorBuffers, Wind};
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct VectorWorkLenArgs {
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<usize>,
        }
        boundary! { $module, $rm_sht_vector_work_len, VectorWorkLenArgs,
        pub unsafe extern "C" fn $rm_sht_vector_work_len(
            args: VectorWorkLenArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                put(out, ricemath_sht::vector_work_len(args.top, args.n_side)).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct VectorSynthesisArgs {
            /// The Rust argument `gradient`. See docs/c-api.md.
            pub gradient: Input<Complex<$real>>,
            /// The Rust argument `curl`. See docs/c-api.md.
            pub curl: Input<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `north`. See docs/c-api.md.
            pub north: Output<$real>,
            /// The Rust argument `east`. See docs/c-api.md.
            pub east: Output<$real>,
            /// The Rust argument `work`. See docs/c-api.md.
            pub work: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_vector_synthesis, VectorSynthesisArgs,
        pub unsafe extern "C" fn $rm_sht_vector_synthesis(
            args: VectorSynthesisArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.gradient.ptr, args.gradient.len, "gradient", false), region(args.curl.ptr, args.curl.len, "curl", false), region(args.north.ptr, args.north.len, "north", true), region(args.east.ptr, args.east.len, "east", true), region(args.work.ptr, args.work.len, "work", true), region(args.scratch.ptr, args.scratch.len, "scratch", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let gradient = check.read(args.gradient, "gradient")?;
                let curl = check.read(args.curl, "curl")?;
                let north = check.write(args.north, "north")?;
                let east = check.write(args.east, "east")?;
                let work = check.write(args.work, "work")?;
                let scratch = check.write(args.scratch, "scratch")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let gradient = unsafe { gradient.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let curl = unsafe { curl.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let north = unsafe { north.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let east = unsafe { east.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let work = unsafe { work.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let scratch = unsafe { scratch.slice_mut() };
                ricemath_sht::vector_synthesis(gradient, curl, args.top, args.radius, args.n_side, north, east, VectorBuffers::new(work, scratch)).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct GradientFieldArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Input<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `north`. See docs/c-api.md.
            pub north: Output<$real>,
            /// The Rust argument `east`. See docs/c-api.md.
            pub east: Output<$real>,
            /// The Rust argument `work`. See docs/c-api.md.
            pub work: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_gradient_field, GradientFieldArgs,
        pub unsafe extern "C" fn $rm_sht_gradient_field(
            args: GradientFieldArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.coefficients.ptr, args.coefficients.len, "coefficients", false), region(args.north.ptr, args.north.len, "north", true), region(args.east.ptr, args.east.len, "east", true), region(args.work.ptr, args.work.len, "work", true), region(args.scratch.ptr, args.scratch.len, "scratch", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let coefficients = check.read(args.coefficients, "coefficients")?;
                let north = check.write(args.north, "north")?;
                let east = check.write(args.east, "east")?;
                let work = check.write(args.work, "work")?;
                let scratch = check.write(args.scratch, "scratch")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let coefficients = unsafe { coefficients.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let north = unsafe { north.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let east = unsafe { east.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let work = unsafe { work.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let scratch = unsafe { scratch.slice_mut() };
                ricemath_sht::gradient_field(coefficients, args.top, args.radius, args.n_side, north, east, VectorBuffers::new(work, scratch)).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct VectorAnalysisArgs {
            /// The Rust argument `north`. See docs/c-api.md.
            pub north: Input<$real>,
            /// The Rust argument `east`. See docs/c-api.md.
            pub east: Input<$real>,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `iterations`. See docs/c-api.md.
            pub iterations: usize,
            /// The Rust argument `gradient`. See docs/c-api.md.
            pub gradient: Output<Complex<$real>>,
            /// The Rust argument `curl`. See docs/c-api.md.
            pub curl: Output<Complex<$real>>,
            /// The Rust argument `work`. See docs/c-api.md.
            pub work: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_vector_analysis, VectorAnalysisArgs,
        pub unsafe extern "C" fn $rm_sht_vector_analysis(
            args: VectorAnalysisArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.north.ptr, args.north.len, "north", false), region(args.east.ptr, args.east.len, "east", false), region(args.gradient.ptr, args.gradient.len, "gradient", true), region(args.curl.ptr, args.curl.len, "curl", true), region(args.work.ptr, args.work.len, "work", true), region(args.scratch.ptr, args.scratch.len, "scratch", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let north = check.read(args.north, "north")?;
                let east = check.read(args.east, "east")?;
                let gradient = check.write(args.gradient, "gradient")?;
                let curl = check.write(args.curl, "curl")?;
                let work = check.write(args.work, "work")?;
                let scratch = check.write(args.scratch, "scratch")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let north = unsafe { north.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let east = unsafe { east.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let gradient = unsafe { gradient.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let curl = unsafe { curl.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let work = unsafe { work.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let scratch = unsafe { scratch.slice_mut() };
                ricemath_sht::vector_analysis(Wind::new(north, east), args.n_side, args.top, args.radius, args.iterations, gradient, curl, VectorBuffers::new(work, scratch)).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct DivergenceArgs {
            /// The Rust argument `north`. See docs/c-api.md.
            pub north: Input<$real>,
            /// The Rust argument `east`. See docs/c-api.md.
            pub east: Input<$real>,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `iterations`. See docs/c-api.md.
            pub iterations: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<Complex<$real>>,
            /// The Rust argument `work`. See docs/c-api.md.
            pub work: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_divergence, DivergenceArgs,
        pub unsafe extern "C" fn $rm_sht_divergence(
            args: DivergenceArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.north.ptr, args.north.len, "north", false), region(args.east.ptr, args.east.len, "east", false), region(args.out.ptr, args.out.len, "out", true), region(args.work.ptr, args.work.len, "work", true), region(args.scratch.ptr, args.scratch.len, "scratch", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let north = check.read(args.north, "north")?;
                let east = check.read(args.east, "east")?;
                let out = check.write(args.out, "out")?;
                let work = check.write(args.work, "work")?;
                let scratch = check.write(args.scratch, "scratch")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let north = unsafe { north.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let east = unsafe { east.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let work = unsafe { work.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let scratch = unsafe { scratch.slice_mut() };
                ricemath_sht::divergence(Wind::new(north, east), args.n_side, args.top, args.radius, args.iterations, out, VectorBuffers::new(work, scratch)).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct VerticalCurlArgs {
            /// The Rust argument `north`. See docs/c-api.md.
            pub north: Input<$real>,
            /// The Rust argument `east`. See docs/c-api.md.
            pub east: Input<$real>,
            /// The Rust argument `n_side`. See docs/c-api.md.
            pub n_side: usize,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `iterations`. See docs/c-api.md.
            pub iterations: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<Complex<$real>>,
            /// The Rust argument `work`. See docs/c-api.md.
            pub work: Output<Complex<$real>>,
            /// The Rust argument `scratch`. See docs/c-api.md.
            pub scratch: Output<$real>,
        }
        boundary! { $module, $rm_sht_vertical_curl, VerticalCurlArgs,
        pub unsafe extern "C" fn $rm_sht_vertical_curl(
            args: VerticalCurlArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.north.ptr, args.north.len, "north", false), region(args.east.ptr, args.east.len, "east", false), region(args.out.ptr, args.out.len, "out", true), region(args.work.ptr, args.work.len, "work", true), region(args.scratch.ptr, args.scratch.len, "scratch", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let north = check.read(args.north, "north")?;
                let east = check.read(args.east, "east")?;
                let out = check.write(args.out, "out")?;
                let work = check.write(args.work, "work")?;
                let scratch = check.write(args.scratch, "scratch")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let north = unsafe { north.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let east = unsafe { east.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let work = unsafe { work.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let scratch = unsafe { scratch.slice_mut() };
                ricemath_sht::vertical_curl(Wind::new(north, east), args.n_side, args.top, args.radius, args.iterations, out, VectorBuffers::new(work, scratch)).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct LaplacianArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
        }
        boundary! { $module, $rm_sht_laplacian, LaplacianArgs,
        pub unsafe extern "C" fn $rm_sht_laplacian(
            args: LaplacianArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.coefficients.ptr, args.coefficients.len, "coefficients", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let coefficients = check.write(args.coefficients, "coefficients")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let coefficients = unsafe { coefficients.slice_mut() };
                ricemath_sht::laplacian(coefficients, args.top, args.radius).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct InverseLaplacianArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
        }
        boundary! { $module, $rm_sht_inverse_laplacian, InverseLaplacianArgs,
        pub unsafe extern "C" fn $rm_sht_inverse_laplacian(
            args: InverseLaplacianArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.coefficients.ptr, args.coefficients.len, "coefficients", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let coefficients = check.write(args.coefficients, "coefficients")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let coefficients = unsafe { coefficients.slice_mut() };
                ricemath_sht::inverse_laplacian(coefficients, args.top, args.radius).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct GaussianSmoothArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `sigma`. See docs/c-api.md.
            pub sigma: $real,
        }
        boundary! { $module, $rm_sht_gaussian_smooth, GaussianSmoothArgs,
        pub unsafe extern "C" fn $rm_sht_gaussian_smooth(
            args: GaussianSmoothArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.coefficients.ptr, args.coefficients.len, "coefficients", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let coefficients = check.write(args.coefficients, "coefficients")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let coefficients = unsafe { coefficients.slice_mut() };
                ricemath_sht::gaussian_smooth(coefficients, args.top, args.radius, args.sigma).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct LaplacianUArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `uncertainty`. See docs/c-api.md.
            pub uncertainty: Output<ComplexVariance<$real>>,
        }
        boundary! { $module, $rm_sht_laplacian_u, LaplacianUArgs,
        pub unsafe extern "C" fn $rm_sht_laplacian_u(
            args: LaplacianUArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.coefficients.ptr, args.coefficients.len, "coefficients", true), region(args.std_dev.ptr, args.std_dev.len, "std_dev", false), region(args.uncertainty.ptr, args.uncertainty.len, "uncertainty", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let coefficients = check.write(args.coefficients, "coefficients")?;
                let std_dev = check.read(args.std_dev, "std_dev")?;
                let uncertainty = check.write(args.uncertainty, "uncertainty")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let coefficients = unsafe { coefficients.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let std_dev = unsafe { std_dev.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let uncertainty = unsafe { uncertainty.slice_mut() };
                ricemath_sht::laplacian_u(coefficients, std_dev, args.top, args.radius, uncertainty).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct InverseLaplacianUArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `uncertainty`. See docs/c-api.md.
            pub uncertainty: Output<ComplexVariance<$real>>,
        }
        boundary! { $module, $rm_sht_inverse_laplacian_u, InverseLaplacianUArgs,
        pub unsafe extern "C" fn $rm_sht_inverse_laplacian_u(
            args: InverseLaplacianUArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.coefficients.ptr, args.coefficients.len, "coefficients", true), region(args.std_dev.ptr, args.std_dev.len, "std_dev", false), region(args.uncertainty.ptr, args.uncertainty.len, "uncertainty", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let coefficients = check.write(args.coefficients, "coefficients")?;
                let std_dev = check.read(args.std_dev, "std_dev")?;
                let uncertainty = check.write(args.uncertainty, "uncertainty")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let coefficients = unsafe { coefficients.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let std_dev = unsafe { std_dev.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let uncertainty = unsafe { uncertainty.slice_mut() };
                ricemath_sht::inverse_laplacian_u(coefficients, std_dev, args.top, args.radius, uncertainty).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct GaussianSmoothUArgs {
            /// The Rust argument `coefficients`. See docs/c-api.md.
            pub coefficients: Output<Complex<$real>>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `sigma`. See docs/c-api.md.
            pub sigma: $real,
            /// The Rust argument `uncertainty`. See docs/c-api.md.
            pub uncertainty: Output<ComplexVariance<$real>>,
        }
        boundary! { $module, $rm_sht_gaussian_smooth_u, GaussianSmoothUArgs,
        pub unsafe extern "C" fn $rm_sht_gaussian_smooth_u(
            args: GaussianSmoothUArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.coefficients.ptr, args.coefficients.len, "coefficients", true), region(args.std_dev.ptr, args.std_dev.len, "std_dev", false), region(args.uncertainty.ptr, args.uncertainty.len, "uncertainty", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let coefficients = check.write(args.coefficients, "coefficients")?;
                let std_dev = check.read(args.std_dev, "std_dev")?;
                let uncertainty = check.write(args.uncertainty, "uncertainty")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let coefficients = unsafe { coefficients.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let std_dev = unsafe { std_dev.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let uncertainty = unsafe { uncertainty.slice_mut() };
                ricemath_sht::gaussian_smooth_u(coefficients, std_dev, args.top, args.radius, args.sigma, uncertainty).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct Wigner3jArgs {
            /// The Rust argument `j1`. See docs/c-api.md.
            pub j1: usize,
            /// The Rust argument `j2`. See docs/c-api.md.
            pub j2: usize,
            /// The Rust argument `j3`. See docs/c-api.md.
            pub j3: usize,
            /// The Rust argument `m1`. See docs/c-api.md.
            pub m1: isize,
            /// The Rust argument `m2`. See docs/c-api.md.
            pub m2: isize,
            /// The Rust argument `m3`. See docs/c-api.md.
            pub m3: isize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_wigner_3j, Wigner3jArgs,
        pub unsafe extern "C" fn $rm_sht_wigner_3j(
            args: Wigner3jArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                put(out, ricemath_sht::wigner_3j::<$real>(args.j1, args.j2, args.j3, args.m1, args.m2, args.m3)?).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct Wigner3jRangeArgs {
            /// The Rust argument `j1`. See docs/c-api.md.
            pub j1: usize,
            /// The Rust argument `j2`. See docs/c-api.md.
            pub j2: usize,
            /// The Rust argument `m1`. See docs/c-api.md.
            pub m1: isize,
            /// The Rust argument `m2`. See docs/c-api.md.
            pub m2: isize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<usize>,
        }
        boundary! { $module, $rm_sht_wigner_3j_range, Wigner3jRangeArgs,
        pub unsafe extern "C" fn $rm_sht_wigner_3j_range(
            args: Wigner3jRangeArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                (|| -> Result<(), Fault> { let (low, count) = ricemath_sht::wigner_3j_range(args.j1, args.j2, args.m1, args.m2)?; match out { [a, b] => { *a = low; *b = count; Ok(()) } _ => Err(Fault::length("out", 2, out.len())) } })()
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct Wigner3jAllArgs {
            /// The Rust argument `j1`. See docs/c-api.md.
            pub j1: usize,
            /// The Rust argument `j2`. See docs/c-api.md.
            pub j2: usize,
            /// The Rust argument `m1`. See docs/c-api.md.
            pub m1: isize,
            /// The Rust argument `m2`. See docs/c-api.md.
            pub m2: isize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
            /// The Rust argument `first`. See docs/c-api.md.
            pub first: Output<usize>,
        }
        boundary! { $module, $rm_sht_wigner_3j_all, Wigner3jAllArgs,
        pub unsafe extern "C" fn $rm_sht_wigner_3j_all(
            args: Wigner3jAllArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true), region(args.first.ptr, args.first.len, "first", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                let first = check.write(args.first, "first")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let first = unsafe { first.slice_mut() };
                (|| -> Result<(), Fault> { let value = ricemath_sht::wigner_3j_all(args.j1, args.j2, args.m1, args.m2, out)?; match first { [a] => { *a = value; Ok(()) } _ => Err(Fault::length("first", 1, first.len())) } })()
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct ClebschGordanArgs {
            /// The Rust argument `j1`. See docs/c-api.md.
            pub j1: usize,
            /// The Rust argument `m1`. See docs/c-api.md.
            pub m1: isize,
            /// The Rust argument `j2`. See docs/c-api.md.
            pub j2: usize,
            /// The Rust argument `m2`. See docs/c-api.md.
            pub m2: isize,
            /// The Rust argument `j`. See docs/c-api.md.
            pub j: usize,
            /// The Rust argument `m`. See docs/c-api.md.
            pub m: isize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_clebsch_gordan, ClebschGordanArgs,
        pub unsafe extern "C" fn $rm_sht_clebsch_gordan(
            args: ClebschGordanArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                put(out, ricemath_sht::clebsch_gordan::<$real>(args.j1, args.m1, args.j2, args.m2, args.j, args.m)?).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct GauntArgs {
            /// The Rust argument `l1`. See docs/c-api.md.
            pub l1: usize,
            /// The Rust argument `l2`. See docs/c-api.md.
            pub l2: usize,
            /// The Rust argument `l3`. See docs/c-api.md.
            pub l3: usize,
            /// The Rust argument `m1`. See docs/c-api.md.
            pub m1: isize,
            /// The Rust argument `m2`. See docs/c-api.md.
            pub m2: isize,
            /// The Rust argument `m3`. See docs/c-api.md.
            pub m3: isize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_gaunt, GauntArgs,
        pub unsafe extern "C" fn $rm_sht_gaunt(
            args: GauntArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                put(out, ricemath_sht::gaunt::<$real>(args.l1, args.l2, args.l3, args.m1, args.m2, args.m3)?).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct MaskCouplingArgs {
            /// The Rust argument `w`. See docs/c-api.md.
            pub w: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_mask_coupling, MaskCouplingArgs,
        pub unsafe extern "C" fn $rm_sht_mask_coupling(
            args: MaskCouplingArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.w.ptr, args.w.len, "w", false), region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let w = check.read(args.w, "w")?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let w = unsafe { w.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                ricemath_sht::mask_coupling(w, args.top, out).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct BinMatrixArgs {
            /// The Rust argument `m`. See docs/c-api.md.
            pub m: Input<$real>,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `edges`. See docs/c-api.md.
            pub edges: Input<usize>,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_bin_matrix, BinMatrixArgs,
        pub unsafe extern "C" fn $rm_sht_bin_matrix(
            args: BinMatrixArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.m.ptr, args.m.len, "m", false), region(args.edges.ptr, args.edges.len, "edges", false), region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let m = check.read(args.m, "m")?;
                let edges = check.read(args.edges, "edges")?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let m = unsafe { m.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let edges = unsafe { edges.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                ricemath_sht::bin_matrix(m, args.top, edges, out).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct BinSpectrumArgs {
            /// The Rust argument `c`. See docs/c-api.md.
            pub c: Input<$real>,
            /// The Rust argument `edges`. See docs/c-api.md.
            pub edges: Input<usize>,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_bin_spectrum, BinSpectrumArgs,
        pub unsafe extern "C" fn $rm_sht_bin_spectrum(
            args: BinSpectrumArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.c.ptr, args.c.len, "c", false), region(args.edges.ptr, args.edges.len, "edges", false), region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let c = check.read(args.c, "c")?;
                let edges = check.read(args.edges, "edges")?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let c = unsafe { c.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let edges = unsafe { edges.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                ricemath_sht::bin_spectrum(c, edges, out).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct DecoupleWorkLenArgs {
            /// The Rust argument `n`. See docs/c-api.md.
            pub n: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<usize>,
        }
        boundary! { $module, $rm_sht_decouple_work_len, DecoupleWorkLenArgs,
        pub unsafe extern "C" fn $rm_sht_decouple_work_len(
            args: DecoupleWorkLenArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                put(out, ricemath_sht::decouple_work_len(args.n)).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct DecoupleArgs {
            /// The Rust argument `k`. See docs/c-api.md.
            pub k: Input<$real>,
            /// The Rust argument `n`. See docs/c-api.md.
            pub n: usize,
            /// The Rust argument `c`. See docs/c-api.md.
            pub c: Input<$real>,
            /// The Rust argument `work`. See docs/c-api.md.
            pub work: Output<Wide>,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_decouple, DecoupleArgs,
        pub unsafe extern "C" fn $rm_sht_decouple(
            args: DecoupleArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.k.ptr, args.k.len, "k", false), region(args.c.ptr, args.c.len, "c", false), region(args.work.ptr, args.work.len, "work", true), region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let k = check.read(args.k, "k")?;
                let c = check.read(args.c, "c")?;
                let work = check.write(args.work, "work")?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let k = unsafe { k.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let c = unsafe { c.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let work = unsafe { work.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                ricemath_sht::decouple(k, args.n, c, work, out).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct DecoupleUArgs {
            /// The Rust argument `k`. See docs/c-api.md.
            pub k: Input<$real>,
            /// The Rust argument `n`. See docs/c-api.md.
            pub n: usize,
            /// The Rust argument `c`. See docs/c-api.md.
            pub c: Input<$real>,
            /// The Rust argument `std_dev`. See docs/c-api.md.
            pub std_dev: Input<$real>,
            /// The Rust argument `work`. See docs/c-api.md.
            pub work: Output<Wide>,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
            /// The Rust argument `uncertainty`. See docs/c-api.md.
            pub uncertainty: Output<$real>,
        }
        boundary! { $module, $rm_sht_decouple_u, DecoupleUArgs,
        pub unsafe extern "C" fn $rm_sht_decouple_u(
            args: DecoupleUArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.k.ptr, args.k.len, "k", false), region(args.c.ptr, args.c.len, "c", false), region(args.std_dev.ptr, args.std_dev.len, "std_dev", false), region(args.work.ptr, args.work.len, "work", true), region(args.out.ptr, args.out.len, "out", true), region(args.uncertainty.ptr, args.uncertainty.len, "uncertainty", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let k = check.read(args.k, "k")?;
                let c = check.read(args.c, "c")?;
                let std_dev = check.read(args.std_dev, "std_dev")?;
                let work = check.write(args.work, "work")?;
                let out = check.write(args.out, "out")?;
                let uncertainty = check.write(args.uncertainty, "uncertainty")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let k = unsafe { k.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let c = unsafe { c.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let std_dev = unsafe { std_dev.slice() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let work = unsafe { work.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let uncertainty = unsafe { uncertainty.slice_mut() };
                ricemath_sht::decouple_u(k, args.n, c, std_dev, work, out, uncertainty).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct ApodisedCapArgs {
            /// The Rust argument `theta`. See docs/c-api.md.
            pub theta: $real,
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `width`. See docs/c-api.md.
            pub width: $real,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_apodised_cap, ApodisedCapArgs,
        pub unsafe extern "C" fn $rm_sht_apodised_cap(
            args: ApodisedCapArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                put(out, ricemath_sht::apodised_cap::<$real>(args.theta, args.radius, args.width)?).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct ApodisedCapWorkLenArgs {
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<usize>,
        }
        boundary! { $module, $rm_sht_apodised_cap_work_len, ApodisedCapWorkLenArgs,
        pub unsafe extern "C" fn $rm_sht_apodised_cap_work_len(
            args: ApodisedCapWorkLenArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                put(out, ricemath_sht::apodised_cap_work_len(args.top)).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
        /// Arguments for the corresponding C export.
        #[repr(C)]
        #[derive(Debug, Clone, Copy)]
        pub struct ApodisedCapSpectrumArgs {
            /// The Rust argument `radius`. See docs/c-api.md.
            pub radius: $real,
            /// The Rust argument `width`. See docs/c-api.md.
            pub width: $real,
            /// The Rust argument `top`. See docs/c-api.md.
            pub top: usize,
            /// The Rust argument `work`. See docs/c-api.md.
            pub work: Output<Wide>,
            /// The Rust argument `out`. See docs/c-api.md.
            pub out: Output<$real>,
        }
        boundary! { $module, $rm_sht_apodised_cap_spectrum, ApodisedCapSpectrumArgs,
        pub unsafe extern "C" fn $rm_sht_apodised_cap_spectrum(
            args: ApodisedCapSpectrumArgs,
            detail: *mut Detail,
        ) -> i32 {
            let report = report_pointer(detail, &[region(args.work.ptr, args.work.len, "work", true), region(args.out.ptr, args.out.len, "out", true)]);
            let run = || -> Result<(), Fault> {
                let mut check = Check::new(detail)?;
                let work = check.write(args.work, "work")?;
                let out = check.write(args.out, "out")?;
                check.done()?;
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let work = unsafe { work.slice_mut() };
                // SAFETY: Buffer bounds and overlap were checked. The caller supplies live storage.
                let out = unsafe { out.slice_mut() };
                ricemath_sht::apodised_cap_spectrum(args.radius, args.width, args.top, work, out).map_err(Fault::from)
            };
            // SAFETY: The caller supplies the optional detail storage.
            unsafe { finish(run, report) }
        }
        }
    };
}
pub(crate) use extra;
