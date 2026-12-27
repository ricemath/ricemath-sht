# PLAN: ricemath-sht

Status: seeded. The seed holds the error type, `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`, the fixtures of every planned function and
the gate. The other functions come row by row. The crate and the Python package are published as 0.1.0.

Spherical harmonic transforms for f32 and f64 on Gauss-Legendre and equiangular grids, rotation of the coefficients, angular power spectra, spin-weighted transforms and equal-area grids, with uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Functions

- `quadrature`: gauss_legendre_rings(cosines, weights) (seed)
- `uncertainty`: ComplexVariance, Polar, polar(value, variance) (seed)
- `legendre`: legendre_column(m, cosine, out) (out[i] is the function of degree m + i)
- `transform`: Grid { rings: Rings, longitudes }, Rings { GaussLegendre, ClenshawCurtis, Fejer, DriscollHealy }, coefficient_index(top, l, m), synthesis(coefficients, top, grid, map, scratch), analysis(map, grid, top, coefficients, scratch), synthesis_at(coefficients, top, longitude, cosine), synthesis_u, analysis_u
- `rings`: ring_weights(rings, cosines, weights)
- `rotation`: wigner_d(l, beta, out), rotate(coefficients, top, alpha, beta, gamma, scratch), rotate_u, power_spectrum(coefficients, top, out), power_spectrum_u
- `spin`: spin_column(spin, m, theta, out), spin_synthesis, spin_analysis (spin from -2 to 2), equal_area_rings(n_side, out), and their _u forms
- `wigner3j`: wigner_3j(j1, j2, j3, m1, m2, m3), wigner_3j_range, wigner_3j_all(j1, j2, m1, m2, out), clebsch_gordan(j1, m1, j2, m2, j, m), gaunt(l1, l2, l3, m1, m2, m3); no `_u` forms (integer inputs)
- `masked`: mask_coupling(w, top, out), bin_matrix, bin_spectrum, decouple(k, n, c, work, out), decouple_u, apodised_cap(theta, radius, width), apodised_cap_spectrum(radius, width, top, work, out); `_u` only for decouple
- `vector`: vector_synthesis, gradient_field, vector_analysis, divergence, vertical_curl, laplacian, inverse_laplacian, gaussian_smooth, vector_work_len, and _u forms of the three diagonal ones

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller, and a float function is generic over the sealed trait `Float`.

## Limits of the scope

No map files, no plots, no threads, no maps with a cut sky. Each library has its own private FFT: no library of this family depends on another. The degree limit for Legendre functions and scalar transforms is 16384. The limit for Wigner matrices and rotations is 1024. The limit for spin functions and `n_side` is 4096. `README.md` gives the same limits.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: `libm` for each elementary function, so results have the same bits on every platform.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Uncertainty

Uncertainty parameters (the same rule in every ricemath transform library):
- Each function `f` that takes measured samples gets a second function `f_u` in Rust, C, Go and other languages with no optional arguments. In Python, JavaScript, R, MATLAB and Perl the function `f` takes the optional argument `std_dev` (JavaScript `stdDev`) and then also returns the uncertainty of each output.
- `std_dev` holds one standard uncertainty for each sample, in the unit of the sample, or one value for all samples. Each value is finite and not negative; otherwise an input error names `std_dev`. For complex samples there is one value for the real part and one for the imaginary part. The errors of two samples are independent; the documents say so.
- For a complex output y the result is three numbers for each output: the variance of Re y, the variance of Im y, and their covariance. For a real output it is the standard uncertainty. A helper gives the standard uncertainty of the amplitude and the phase from the three numbers; at an output that is zero within its uncertainty it returns an error or a flag, not a number.
- For a linear transform y = A x these variances are exact, not an approximation: var(y_k) = sum over j of (A_kj std_dev_j)^2. Where a fast method exists (the squares of a Fourier kernel are a transform at twice the frequency), use it, and test it against the direct sum. For a function that is not linear use the first derivative, say so in the document, and test the result against a Monte Carlo run with a fixed seed.
- The value part of `f_u` has the same bits as `f`. A `std_dev` of zeros gives an uncertainty of zero.

## Conventions and measurements

Conventions: Y_lm is orthonormal with the Condon-Shortley sign; coefficients of a real map are stored for m from 0, m by m with l rising; d^l_(ab)(beta) and the angles alpha, beta, gamma are those of D = e^(-i a alpha) d e^(-i b gamma); the spin function is (-1)^s sqrt((2 l + 1) / (4 pi)) d^l_(m,-s)(theta) e^(i m phi).

Measure and report in docs/, not as a pass condition: the time of synthesis and analysis for top degree 255, 1023 and 4095 (the plan asked for at most 3 times the numbers printed in papers).

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator uses mpmath at 50 digits: recurrences, sums over factorials for the Wigner functions, and exact integrals for the ring weights.

## Rows

1. `SHT-LEGENDRE`: associated Legendre functions that are stable to degree 4096
2. `SHT-GAUSS-LEGENDRE-TRANSFORM`: synthesis and analysis of real maps on the Gauss-Legendre grid with uncertainties
3. `SHT-EQUIANGULAR-GRIDS`: weights of the Clenshaw-Curtis, Fejer and Driscoll-Healy grids, and the transforms on them
4. `SHT-ROTATION-AND-POWER`: Wigner functions, rotation of coefficients and the angular power spectrum
5. `SHT-SPIN-AND-EQUAL-AREA`: spin-weighted transforms and equal-area rings
6. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
