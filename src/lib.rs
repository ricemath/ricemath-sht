//! Spherical harmonic transforms for f32 and f64 on Gauss-Legendre and equiangular grids, rotation of the coefficients, angular power spectra, spin-weighted transforms and equal-area grids, with uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`. `PLAN.md` lists the functions that follow.
//!
//! In plain words: the library turns a map on a sphere into a short list of smooth wave patterns
//! ([spherical harmonics](https://en.wikipedia.org/wiki/Spherical_harmonics)), and turns the
//! patterns back into a map. It can also rotate the patterns, find the power at each size of
//! pattern, and carry measurement errors through each step.
//!
//! # Without the standard library
//!
//! The default build selects the feature `std`. For a system without the standard library, add
//! the crate with `default-features = false`:
//!
//! ```toml
//! ricemath-sht = { version = "0.1.0", default-features = false }
//! ```
//!
//! The feature `std` adds nothing to the code today: the crate is `no_std` with no allocation in
//! either build. The crate has no other feature that a user can select.
//!
//! # How it fits
//!
//! - Rings of a grid: [`gauss_legendre_rings`], [`ring_weights`].
//! - Shape functions: [`legendre_column`], [`legendre_value`].
//! - Real maps: [`coefficient_index`], [`synthesis`], [`analysis`], [`synthesis_at`], and the
//!   forms with uncertainty [`synthesis_u`] and [`analysis_u`].
//! - Rotation and power: [`wigner_d`], [`rotate`], [`power_spectrum`], and [`rotate_u`] and
//!   [`power_spectrum_u`].
//! - Fields with spin on an equal-area grid: [`spin_synthesis`], [`spin_analysis`],
//!   [`equal_area_rings`] and the other `spin_*` functions.
//! - Amplitude and phase with uncertainties: [`polar`].
//! - Power spectrum of a masked field: [`mask_coupling`], [`bin_matrix`], [`bin_spectrum`],
//!   [`decouple`], [`decouple_u`], [`apodised_cap`], [`apodised_cap_spectrum`].
//! - Coupling of angular momenta: [`wigner_3j`], [`wigner_3j_all`], [`clebsch_gordan`], [`gaunt`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
#![no_std]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;
mod legendre;
mod masked;
mod number;
mod quadrature;
mod rings;
mod rotation;
mod spin;
mod transform;
mod uncertainty;
mod vector;
mod wigner3j;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use legendre::{MAX_DEGREE, legendre_column, legendre_value};
pub use number::{ExactNumber, Fraction};
pub use quadrature::gauss_legendre_rings;
pub use rings::ring_weights;
pub use uncertainty::{ComplexVariance, Polar, polar};

pub use transform::{
    Grid, Rings, analysis, analysis_u, coefficient_index, synthesis, synthesis_at, synthesis_u,
};

pub use rotation::{power_spectrum, power_spectrum_u, rotate, rotate_u, wigner_d};

pub use spin::{
    RefineBuffers, equal_area_pixels, equal_area_rings, spin_analysis, spin_analysis_refined,
    spin_analysis_u, spin_coefficient_index, spin_column, spin_scratch_len, spin_synthesis,
    spin_synthesis_u, spin_value,
};

pub use self::vector::{
    VectorBuffers, Wind, divergence, gaussian_smooth, gaussian_smooth_u, gradient_field,
    inverse_laplacian, inverse_laplacian_u, laplacian, laplacian_u, vector_analysis,
    vector_synthesis, vector_work_len, vertical_curl,
};

pub use self::wigner3j::{clebsch_gordan, gaunt, wigner_3j, wigner_3j_all, wigner_3j_range};

pub use self::masked::{
    apodised_cap, apodised_cap_spectrum, apodised_cap_work_len, bin_matrix, bin_spectrum, decouple,
    decouple_u, decouple_work_len, mask_coupling,
};

pub use legendre::{legendre_column_ratio, legendre_value_ratio};

pub use masked::{mask_coupling_ratio, bin_matrix_ratio, bin_spectrum_ratio, decouple_ratio, apodised_cap_ratio, apodised_cap_spectrum_ratio};

pub use rotation::{wigner_d_ratio, rotate_ratio};

pub use spin::{spin_column_ratio, spin_value_ratio};

pub use transform::{synthesis_at_ratio, analysis_ratio};

pub use vector::{vector_synthesis_ratio, gradient_field_ratio, vector_analysis_ratio, divergence_ratio, vertical_curl_ratio, laplacian_ratio, inverse_laplacian_ratio, gaussian_smooth_ratio};
