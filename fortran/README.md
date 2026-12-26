# ricemath-sht for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

ricemath-sht does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also gives ring weights, Legendre functions, rotations,
spin transforms, power spectra and uncertainty from your input errors. The library
is written in Rust. This folder is a Fortran module, `ricemath_sht`, that calls it through the C library.
It needs a Fortran 2018 compiler (gfortran) and `fpm`.


## Install

1. Build the C library: `cargo build --release --manifest-path capi/Cargo.toml`. This makes `target/release/libricemath_sht_capi.a`.
2. Build the module and run its tests: `bash fortran/check.sh`.
3. In your own program, write `use ricemath_sht`. Compile `fortran/src/ricemath_sht.f90` with it and link the library:
   `gfortran -std=f2018 fortran/src/ricemath_sht.f90 myprog.f90 -o myprog -Ltarget/release -l:libricemath_sht_capi.a -ldl -lpthread -lm`

You can also add the folder `fortran/` as an `fpm` dependency.

## Types

- `sht_dp` and `sht_sp` are the kinds of double and single precision (`real(c_double)`, `real(c_float)`).
- Complex numbers are `complex(sht_dp)` (or `complex(sht_sp)`). Arrays are assumed-shape and contiguous.
- `sht_grid` is a grid: `kind`, `count` (the number of rings) and `longitudes`.
  Kinds: `SHT_GAUSS_LEGENDRE`, `SHT_CLENSHAW_CURTIS`, `SHT_FEJER`, `SHT_DRISCOLL_HEALY`.
- Every routine is a subroutine. The last required argument is `status`.
- Each routine has a single-precision form with `_f32` at the end, for example `sht_synthesis_f32`.
- A routine with a `std_dev` argument takes an optional `std_dev` and an output for the uncertainty.
  When you give `std_dev`, you must also give the output. Fortran has optional arguments, so no separate `_u` routine exists.

## Example

```fortran
program example
  use ricemath_sht
  implicit none
  real(sht_dp) :: cosines(3), weights(3)
  integer :: status
  call sht_gauss_legendre_rings(cosines, weights, status)
  if (status /= SHT_OK) then
    print "(a)", sht_status_text(status)
    stop 1
  end if
  print "(2f20.16)", cosines(1), weights(1)
  call sht_gauss_legendre_rings(cosines, weights(1:2), status)
  print "(i0,1x,a)", status, sht_status_text(status)
end program example
```

Output:

```
  0.7745966692414834  0.5555555555555552
2 an array has the wrong length
```

The first line shows the first cosine and its weight. The weight differs from the exact 5/9 only in the last digits.
The second call has arrays of different length. It returns status 2 and does not stop the program.
The same file is `fortran/example/example.f90`.

## Errors

Each routine sets `status`. `SHT_OK` (0) means success. Other codes:
1 `SHT_INVALID` (bad input, grid kind or overlap), 2 `SHT_LENGTH` (an array has the wrong length),
3 `SHT_OVERFLOW` (a size is too large), 4 `SHT_NULL` (a required array is missing), 5 `SHT_INTERNAL`.
`sht_status_text(status)` gives a short text for a code.
A rejected call does not stop the program. Always test `status`. A negative integer argument gives `SHT_INVALID`.
An output array stays unchanged or is set to zero after an error; do not use it.

## Functions that Fortran cannot offer

- Callbacks: no function of the C header takes a callback.
- Vector fields (gradient, divergence, curl, Laplacian, smoothing) and the Wigner 3j, Clebsch-Gordan and Gaunt
  functions are not in the C header, so the module has no routine for them.

## Functions

Angles are in radians. `cosine` and `x` are cosines of the colatitude, in [-1, 1]. Degrees and orders are
integers. The coefficient array holds one complex value for each pair of degree `l` and order `m`, with `0 <= m <= l <= top`.
Use `sht_coefficient_index` to find the position of a pair. The `_f32` form of each routine has the same arguments in single precision.

### sht_gauss_legendre_rings

`call sht_gauss_legendre_rings(cosines, weights, status)`

**In plain words:** It gives the rings of the grid that is best for adding up a function on a sphere. For each ring it gives the cosine of the colatitude and a weight.

**Inputs:** `cosines`, `weights`: output arrays of the same size, 1 to 65535 items.

**Result:** The cosines, from the north pole to the south pole, and the weights. The weights add up to 2.

**It fails when:** an array is empty or has more than 65535 items, or the two arrays differ in length (`SHT_LENGTH`).

### sht_legendre_column

`call sht_legendre_column(m, cosine, out, status)`

**In plain words:** It gives the latitude part of the wave patterns of one order, for many degrees at once.

**Inputs:** `m`: the order, at most 16384. `cosine`: finite, in [-1, 1]. `out`: output array, not empty, that does not reach a degree above 16384.

**Result:** `out(i)` is the value for degree `m + i - 1`, with unit norm and the Condon–Shortley sign.

**It fails when:** `m` is negative or too large, `cosine` is outside [-1, 1] (`SHT_INVALID`), or `out` is empty (`SHT_LENGTH`).

### sht_legendre_value

`call sht_legendre_value(m, degree, x, value, status)`

**In plain words:** It gives one value of the latitude part of one wave pattern.

**Inputs:** `m`: order. `degree`: from `m` to 16384. `x`: cosine of the colatitude, in [-1, 1].

**Result:** `value` is the orthonormal associated Legendre function of order `m` and degree `degree` at `x`.

**It fails when:** `degree < m`, `degree > 16384`, `m` is negative or above 16384, or `x` is outside [-1, 1] (`SHT_INVALID`). `value` is then 0.

### sht_ring_weights

`call sht_ring_weights(rings, cosines, weights, status)`

**In plain words:** It gives the rings and weights for any of the four grid kinds.

**Inputs:** `rings`: a `sht_grid`; `count` is 1 to 65535 (at least 2 for Clenshaw–Curtis). `cosines`, `weights`: output arrays with exactly `count` items.

**Result:** The cosines, from north to south, and the weights. The weights add up to 2.

**It fails when:** `count` is out of range or the grid kind is unknown (`SHT_INVALID`), or an array has another length (`SHT_LENGTH`).

### sht_coefficient_index

`call sht_coefficient_index(top, l, m, index, status)`

**In plain words:** It tells where the coefficient of degree `l` and order `m` sits in the coefficient array.

**Inputs:** `top`: top degree. `l`: degree, at most `top`. `m`: order, at most `l`.

**Result:** `index`, the zero-based position. `index` is -1 after an error.

**It fails when:** an argument is negative, `l > top` or `m > l` (`SHT_INVALID`).

### sht_synthesis_at

`call sht_synthesis_at(coefficients, top, longitude, cosine, value, status)`

**In plain words:** It gives the value of the map at one point.

**Inputs:** `coefficients`: complex array of all coefficients up to `top`. `longitude`: radians. `cosine`: in [-1, 1].

**Result:** `value`, the map value at that point. It is 0 after an error.

**It fails when:** `top` is negative, `coefficients` has too few items (`SHT_LENGTH`), or `cosine` is outside [-1, 1].

### sht_grid_scratch_len

`call sht_grid_scratch_len(grid, top, n, status)`

**In plain words:** It tells how large the work buffer of a grid transform is. `sht_synthesis` and `sht_analysis` allocate this buffer for you; call this routine only to know the size.

**Inputs:** `grid`: a `sht_grid`. `top`: top degree.

**Result:** `n`, the number of real items. It is 0 after an error.

**It fails when:** `top` is negative or the grid is not valid (`SHT_INVALID`).

### sht_synthesis

`call sht_synthesis(coefficients, top, grid, map, status [, std_dev, uncertainty])`

**In plain words:** It builds a map on a ring grid from coefficients.

**Inputs:** `coefficients`: complex array up to `top`. `grid`: a `sht_grid`. `map`: output array with one item for each pixel (the sum of the longitudes of all rings). Optional: `std_dev`, the standard deviation of each coefficient (same unit as the coefficients), and `uncertainty`, an output array of the size of `map`.

**Result:** `map`. With `std_dev`, `uncertainty` holds the standard deviation of each pixel, from the exact formula.

**It fails when:** `top` is negative, the grid is invalid (`SHT_INVALID`), an array has the wrong length (`SHT_LENGTH`), or you give `std_dev` without `uncertainty`.

### sht_analysis

`call sht_analysis(map, grid, top, coefficients, status [, std_dev, variance])`

**In plain words:** It finds the coefficients of a map that you measured.

**Inputs:** `map`: real array, one item for each pixel. `grid`: a `sht_grid`. `top`: top degree. `coefficients`: output complex array. Optional: `std_dev`, the standard deviation of each pixel (the unit of the map), and `variance`, an output for the variances of the coefficients.

**Result:** `coefficients`; `variance` when `std_dev` is given.

**It fails when:** the grid or `top` is invalid (`SHT_INVALID`), or an array has the wrong length (`SHT_LENGTH`).

### sht_wigner_d

`call sht_wigner_d(l, beta, out, status)`

**In plain words:** It gives the numbers that turn the patterns of degree `l` when you tilt the sphere by the angle `beta`.

**Inputs:** `l`: degree. `beta`: radians. `out`: output array of the size the C library needs for `l` (`(2l+1)**2` items).

**Result:** The Wigner small-d matrix, real.

**It fails when:** `l` is negative (`SHT_INVALID`) or `out` has the wrong length (`SHT_LENGTH`).

### sht_rotate

`call sht_rotate(coefficients, top, alpha, beta, gamma, status [, std_dev, uncertainty])`

**In plain words:** It turns a whole sky, as if you looked from another direction.

**Inputs:** `coefficients`: complex array up to `top`, changed in place. `alpha`, `beta`, `gamma`: Euler angles in radians. Optional: `std_dev` (the unit of the coefficients) and `uncertainty`, an output for the rotated errors.

**Result:** The rotated coefficients.

**It fails when:** `top` is negative (`SHT_INVALID`) or an array has the wrong length (`SHT_LENGTH`).

### sht_power_spectrum

`call sht_power_spectrum(coefficients, top, out, status [, std_dev, uncertainty, noise_bias])`

**In plain words:** It tells how much power each size of pattern carries.

**Inputs:** `coefficients`: complex array up to `top`. `out`: output array with `top + 1` items. Optional: `std_dev`, `uncertainty` and `noise_bias`, output arrays of the same size as `out`.

**Result:** `out(l+1)` is the power of degree `l`, in the square of the unit of the coefficients.

**It fails when:** `top` is negative (`SHT_INVALID`) or an array has the wrong length (`SHT_LENGTH`).

### sht_spin_column

`call sht_spin_column(spin, m, theta, out, status)`

**In plain words:** It gives the latitude part of the spin wave patterns of one order, for many degrees.

**Inputs:** `spin`: the spin weight. `m`: order. `theta`: colatitude in radians. `out`: output array.

**Result:** `out(i)` is the spin-weighted function for degree `max(|spin|, |m|) + i - 1`.

**It fails when:** an argument is out of range (`SHT_INVALID`) or `out` has the wrong length (`SHT_LENGTH`).

### sht_spin_value

`call sht_spin_value(spin, m, degree, theta, value, status)`

**In plain words:** It gives one value of a spin wave pattern.

**Inputs:** `spin`, `m`, `degree`: integers, with `degree >= max(|spin|, |m|)`. `theta`: radians.

**Result:** `value`, real. It is 0 after an error.

**It fails when:** an argument is out of range (`SHT_INVALID`).

### sht_equal_area_rings

`call sht_equal_area_rings(n_side, out, status)`

**In plain words:** It gives the rings of the equal-area pixel grid.

**Inputs:** `n_side`: the grid size. `out`: output array with one item for each ring.

**Result:** The cosines of the ring colatitudes, from north to south.

**It fails when:** `n_side` is not valid (`SHT_INVALID`) or `out` has the wrong length (`SHT_LENGTH`).

### sht_equal_area_pixels

`call sht_equal_area_pixels(n_side, n, status)`

**In plain words:** It gives the number of pixels of the equal-area grid.

**Inputs:** `n_side`: the grid size.

**Result:** `n`, the pixel count. It is 0 after an error.

**It fails when:** `n_side` is not valid (`SHT_INVALID`).

### sht_spin_scratch_len

`call sht_spin_scratch_len(top, n, status)`

**In plain words:** It tells how large the work buffer of a spin transform is. The spin routines allocate it for you.

**Inputs:** `top`: top degree.

**Result:** `n`, the number of real items.

**It fails when:** `top` is negative (`SHT_INVALID`).

### sht_spin_coefficient_index

`call sht_spin_coefficient_index(top, l, m, index, status)`

**In plain words:** It tells where the spin coefficient of degree `l` and order `m` sits in the array.

**Inputs:** `top`, `l`, `m` as in `sht_coefficient_index`.

**Result:** `index`, the zero-based position. It is -1 after an error.

**It fails when:** an argument is negative or out of order (`SHT_INVALID`).

### sht_spin_synthesis

`call sht_spin_synthesis(spin, coefficients, top, n_side, map, status [, std_dev, variance])`

**In plain words:** It builds a spin field (such as galaxy shear) on the equal-area grid.

**Inputs:** `spin`: spin weight. `coefficients`: complex array. `top`: top degree. `n_side`: grid size. `map`: output complex array, one item for each pixel. Optional: `std_dev` and `variance`, an output of shape `(3, pixels)`.

**Result:** `map`, with the variance of each pixel when you give `std_dev`.

**It fails when:** an argument is invalid (`SHT_INVALID`) or an array has the wrong length (`SHT_LENGTH`).

### sht_spin_analysis

`call sht_spin_analysis(spin, map, n_side, top, coefficients, status [, std_dev, variance])`

**In plain words:** It finds the spin coefficients of a field that you measured on the equal-area grid.

**Inputs:** `spin`, `map` (complex, one item for each pixel), `n_side`, `top`, `coefficients` (output). Optional: `std_dev` and `variance`.

**Result:** `coefficients`, with their variances when you give `std_dev`.

**It fails when:** an argument is invalid (`SHT_INVALID`) or an array has the wrong length (`SHT_LENGTH`).

### sht_spin_analysis_refined

`call sht_spin_analysis_refined(spin, map, n_side, top, iterations, coefficients, status)`

**In plain words:** It does the spin analysis again and again, and each pass removes a part of the error of the one before.

**Inputs:** As `sht_spin_analysis`, with `iterations`, the number of passes (not negative).

**Result:** `coefficients`.

**It fails when:** an argument is invalid (`SHT_INVALID`) or an array has the wrong length (`SHT_LENGTH`).

### sht_polar

`call sht_polar(value, variance, out, status)`

**In plain words:** It turns a complex value and its variance into an amplitude and a phase, each with an uncertainty.

**Inputs:** `value`: complex. `variance`: three reals (variance of the real part, of the imaginary part, and their covariance). `out`: real array of 4 items.

**Result:** `out` holds, in order: the amplitude, its standard deviation, the phase in radians (from -pi to pi), and the standard deviation of the phase.

**It fails when:** `value` or a variance is not finite, a variance is negative, or `value` is zero within its uncertainty so that the phase has no meaning (`SHT_INVALID`).

## Changes

- First release: a module with a routine for every function of the C header, in double and single precision.

## Source

https://github.com/ricemath/ricemath-sht/tree/main/fortran

## Release notes

No release is published yet. The list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sht/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
