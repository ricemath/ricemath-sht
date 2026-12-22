# ricemath-sht

Spherical harmonic transforms for f32 and f64 on Gauss-Legendre and equiangular grids, rotation of the coefficients, angular power spectra, spin-weighted transforms and equal-area grids, with uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Status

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
- `legendre_column`, `legendre_value`
- `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`

## Limits

No map files, no plots, no threads, no maps with a cut sky. Each library has its own private FFT: no library of this family depends on another. The largest degree is 4096 in f64; when the accuracy does not hold there, the limit goes to 1024 and the documents say so.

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
