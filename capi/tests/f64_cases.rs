//! All export comparisons with direct Rust calls.
#[cfg(test)]
#[path = "support/mod.rs"]
mod support;
use ricemath_sht::{Complex, ComplexVariance, Polar};
use ricemath_sht_capi::{Detail, Grid, f64_api::*};
use support::{bits, check, input, output};
type Real = f64;
include!("support/cases.rs");
