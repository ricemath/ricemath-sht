// Package sht ports the Rust crate ricemath-sht of this repository to Go.
//
// It has spherical harmonic transforms, rotation of the coefficients, angular
// power spectra, spin-weighted transforms and equal-area grids, with
// uncertainties. It uses the Go standard library only. Angles are in radians,
// as in src/lib.rs of the Rust crate. Each function has the name of the Rust
// function in CamelCase.
package sht

// Version is the version of the port. It equals the version of the Rust crate.
const Version = "0.1.0"

// Float is the set of float types that the functions accept, as the Float
// trait of the Rust crate.
type Float interface{ ~float32 | ~float64 }
