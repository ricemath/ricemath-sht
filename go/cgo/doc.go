// Package shtcgo calls the Rust code of ricemath-sht itself, through the C library of capi/.
//
// It is optional. The pure Go package sht is the default: it needs no C compiler and no Rust
// build. Use this package when you need the exact results of the Rust code.
//
// The package needs cgo and a C compiler. It links the static library
// target/release/libricemath_sht_capi.a, so build it first with
//
//	cargo build --release -p ricemath-sht-capi
//
// With CGO_ENABLED=0 only this package comment is built, and the package has no function.
//
// The package covers 28 C functions of the header capi/include/ricemath_sht.h and the three work
// length functions (VectorWorkLen, DecoupleWorkLen, ApodisedCapWorkLen), each with a float64 form and a
// float32 form, which has the suffix F32. It has no vector, wigner3j or masked function other than
// those three: use package sht for them. The names,
// arguments and results are those of package sht, and the types (Complex, ComplexVariance, Polar,
// Rings, Grid, RefineBuffers) are the types of package sht. The method Grid.ScratchLen of package
// sht is the function GridScratchLen here. SpinScratchLen gives -1 when the C library reports an
// error, because it has no error result in package sht.
//
// An error of the C library is mapped to the error types of package sht, with the name of the
// argument and the reason of the error record: status 1 and 4 are an InvalidInputError, status 2
// is a LengthError that has the name only (the record has no lengths), and status 3 is an
// OverflowError. Status 5 is an InternalError of this package.
//
// The functions have no state and are safe to call from many goroutines when each call has its
// own slices.
//
// Only the Go-only parts stay in package sht: the Complex arithmetic and NewComplex, the Version
// constant, the constructors of Rings and the error types. They have no Rust function with a C
// function.
package shtcgo
