//! Spherical harmonic transforms for f32 and f64 on Gauss-Legendre and equiangular grids, rotation of the coefficients, angular power spectra, spin-weighted transforms and equal-area grids, with uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;
mod legendre;
mod quadrature;
mod rings;
mod rotation;
mod spin;
mod transform;
mod uncertainty;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use legendre::{MAX_DEGREE, legendre_column, legendre_value};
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
