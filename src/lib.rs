//! Spherical harmonic transforms for f32 and f64 on Gauss-Legendre and equiangular grids, rotation of the coefficients, angular power spectra, spin-weighted transforms and equal-area grids, with uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;
mod quadrature;
mod uncertainty;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use quadrature::gauss_legendre_rings;
pub use uncertainty::{ComplexVariance, Polar, polar};
