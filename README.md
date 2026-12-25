# ricemath-sht

This library turns a map on a sphere, such as a map of the sky or of the Earth, into a short list of smooth wave patterns ([spherical harmonics](https://en.wikipedia.org/wiki/Spherical_harmonics)), and turns the patterns back into a map. It can also rotate the patterns, measure how strong each size of pattern is, and tell how uncertain each result is.

It works with `f32` and `f64`, in `no_std` mode with no allocation, and gives the same bits on every platform through libm.

**What you can do with it:**

- Build a map on a sphere from its coefficients, on a ring grid or at one point: `synthesis`, `synthesis_at`.
- Find the coefficients of a map that you measured: `analysis`.
- Get the rings and the weights of a grid: `gauss_legendre_rings`, `ring_weights`.
- Turn a whole sky to another orientation: `rotate`, `wigner_d`.
- Find how much power each size of pattern carries: `power_spectrum`.
- Carry measurement errors through each step with exact formulas: `synthesis_u`, `analysis_u`, `rotate_u`, `power_spectrum_u`.
- Work with fields that have a direction, such as the shear of galaxy shapes, on a grid of equal-area pixels: `spin_synthesis`, `spin_analysis`, `equal_area_rings`.

See [docs/pages/functions.md](docs/pages/functions.md) for plain-word guides, drawings and details of each function.

## Status

<!-- bibliography-counts -->Sources: 24 of 57 public functions have a complete source and method entry; 33 are open gaps, listed in [docs/pages/bibliography.md](docs/pages/bibliography.md).<!-- /bibliography-counts -->

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_sht::gauss_legendre_rings;
let (mut z, mut w) = ([0.0_f64; 2], [0.0; 2]);
gauss_legendre_rings(&mut z, &mut w).unwrap();
assert!((w[0] - 1.0).abs() < 1e-15);
```

## Functions

- `Grid`, `Rings`, `coefficient_index`, `synthesis_at`
- `synthesis`, `analysis`, `synthesis_u`, `analysis_u` on Gauss-Legendre and equiangular grids
- `ring_weights`: Clenshaw-Curtis, Fejer and Driscoll-Healy quadrature
- `wigner_d`, `rotate`, `rotate_u`, `power_spectrum`, `power_spectrum_u`
- `spin_value`, `spin_column`, `equal_area_rings`, `equal_area_pixels`, `spin_coefficient_index`, `spin_scratch_len`, `spin_synthesis`, `spin_analysis`, `spin_analysis_refined`, `spin_synthesis_u`, `spin_analysis_u`
- `mask_coupling`, `bin_matrix`, `bin_spectrum`, `decouple`, `decouple_u`, `apodised_cap`, `apodised_cap_spectrum` (power spectrum of a masked scalar field)
- `wigner_3j`, `wigner_3j_range`, `wigner_3j_all`, `clebsch_gordan`, `gaunt` (integer degrees through 1023)
- `legendre_column`, `legendre_value`
- `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`

## Limits

No map files, no plots, no threads, no maps with a cut sky. Each library has its own private FFT: no library of this family depends on another. The degree limit for Legendre functions and scalar transforms is 16384. The limit for Wigner matrices and rotations is 1024. The limit for spin functions and `n_side` is 4096.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## Gauss-Legendre transform timings

Each measurement uses f64 and a release build. The grid has `top + 1` rings
and `2 * top + 1` longitudes. Buffers are allocated before the clock starts.
Each transform runs once. These times are observations, not pass conditions.

| Top degree | Synthesis | Analysis |
|---|---:|---:|
| 255 | 0.399081076 s | 0.326564909 s |
| 1023 | 11.212106918 s | 12.093125023 s |
| 4095 | 606.876599805 s | 423.795903217 s |

All three degree measurements completed.

The `main` function in `tests/transform.rs` is the standalone timing driver.
The gate uses the test harness and does not call this function.
Build the library with `cargo build --offline --release`. Compile the driver
with `rustc --edition=2024 --cfg test -C opt-level=3 tests/transform.rs
-o target/transform-timing`. Pass the release library
with `--extern ricemath_sht=target/release/libricemath_sht.rlib`. Add each release
dependency output directory with `-L dependency=<directory>`. Run the driver.

The value transforms use O(rings^2 + rings * top^2 + rings * n log n) work.
Equiangular grids need at least `2 * (top + 1)` rings. Gauss-Legendre needs
at least `top + 1` rings. Each grid needs at least `2 * top + 1` longitudes.
Odd Driscoll-Healy counts use interpolatory weights on the same nodes.
The uncertainty transforms square the Legendre kernels ring by ring.
This part costs O(top^3) on a grid with O(top) rings. Squared Fourier kernels
use doubled frequencies through the same private FFT.

## Rotation and power

Wigner matrices use row order with orders from `-l` to `l`.
Rotation uses `D_ab = exp(-i a alpha) d_ab(beta) exp(-i b gamma)`.
The degree limit for Wigner matrices and rotations is 1024 in both floats.
Power uses the transform degree limit of 16384.
Rotation changes coefficients in place. Its real scratch buffer needs at least
`(2*top+1)^2 + 2*(top+1)` entries. Each degree uses only that degree.
Wigner matrix work is O(l^2). Rotation work is O(top^3).

Input errors of stored real and imaginary parts are independent.
Negative orders follow conjugate symmetry and are not independent errors.
Order-zero coefficients must be real. Their imaginary uncertainties have no effect.
`rotate_u` gives exact real and imaginary variances and covariance.
`power_spectrum_u` gives first-derivative standard uncertainty and noise bias.
The noise bias is exact for zero-mean noise with the given variances.
Cosmic variance is separate. These outputs do not include it.
Zero deviations give zero uncertainty. Value outputs match the plain functions
bit for bit. Tests compare rotation variances with independent basis sums.
A fixed-seed Monte Carlo test checks power uncertainty and noise bias.

At degree 1024, sampled row inner products and closed binomial endpoint values
had maximum absolute error below 5.2e-13 in f64 and 3.0e-5 in f32.
The test angles are 1e-6, 0.5, pi/2, 2.25, pi, and -0.75 radians.
The f32 measurement includes angle rounding.
These checks sample row pairs. They do not bound every matrix entry.
Release matrix times were 0.08 to 0.26 seconds for each tested angle and type.
These times are observations, not pass conditions.
Run `cargo test --offline --release --test rotation -- --nocapture`
to repeat the measurements. Existing transform timings are above.

The C99 API is in capi/. It has f64 and f32 exports for each operation.
See [docs/c-api.md](docs/c-api.md) for buffers, status codes and a complete example.
Build it with cargo build --offline --release -p ricemath-sht-capi.

A pure Go port of every function is in `go/` (package `sht`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

A native Ada 2022 port is in `ada/` (Alire crate `ricemath_sht`, generic over `Float` and `Long_Float`); see [docs/ada.md](docs/ada.md).

The Perl module `Math::RiceMath::Sht` is in `perl/` (FFI::Platypus over the C library); see [docs/perl.md](docs/perl.md).

The Java package `com.ricemath.sht` is in [java/](java/README.md). It needs Java 22 or later and has each C function in double and float forms.

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB and Octave functions (`ricemath.sht`, in `matlab/`): [docs/matlab.md](docs/matlab.md)

The Python package is in [python/](python/README.md). It has all Rust functions,
private buffers and optional sample uncertainties. Its wheel holds the C library.
