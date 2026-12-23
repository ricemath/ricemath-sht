# Changelog

## Unreleased

- Add Wigner matrices through degree 1024 and degree-local coefficient rotations.
- Add spin-weighted functions, transforms with exact uncertainty on the equal-area grid, and equal-area rings.
- Add exact rotation covariance and angular power with derivative uncertainty and noise bias.

- Add equiangular ring weights and transforms with exact uncertainty propagation.

- Add Gauss-Legendre synthesis and analysis with a private FFT.
- Add exact variance propagation and real/imaginary covariance.

- `legendre_column` and `legendre_value`: orthonormal associated Legendre functions, stable to degree 4096.
- Seed: `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`, the error type, the fixtures and the gate.
