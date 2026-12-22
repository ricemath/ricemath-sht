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
- `synthesis`, `analysis`, `synthesis_u`, `analysis_u` on Gauss-Legendre grids
- `legendre_column`, `legendre_value`
- `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`

## Limits

No map files, no plots, no threads, no maps with a cut sky. Each library has its own private FFT: no library of this family depends on another. The largest degree is 4096 in f64; when the accuracy does not hold there, the limit goes to 1024 and the documents say so.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.
