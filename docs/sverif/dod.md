SVERIF definitions of done, written from the inputs only, 2026-12-26, base 08c4a910c67a949a293da49c598c96d5ab43cd02

## Input limits

- Read: AGENTS.md, PLAN.md, PROVENANCE.md, every file of spec/ (19 files, JSON text in `.yaml` files), the `pub use` lines of src/lib.rs, `src/error.rs` (the error type), the function names of capi/include/ricemath_sht.h, wasm/js/index.d.ts, the exported names of go/*.go and go/cgo/shtcgo.go, and the `def` lines of python/pyrmathsht/__init__.py.
- Not read: function bodies in src/, tests/, capi/tests/, go/*_test.go, python/tests/, tools/oracle/. No test was run.
- SKIPPED: upstream sources. PROVENANCE.md says "No upstream code is ported"; there is no single upstream module. It names papers (Driscoll and Healy 1994, Schaeffer 2013, Gorski et al. 2005, Goldberg et al. 1967) with `read: none`, and FastTransforms.jl (MIT, may be read) and scipy.special (documentation). No copy is on the machine and the run is offline. D1.8 therefore names the upstream functions from the spec fields and PLAN.md only.
- SKIPPED: the spec field `fields:` of the row text is empty. Spec fields used: name, module, status, functions, signatures, formula, range_note, citations, validation, fixture, types.
- Fixture function names come from the spec `fixture` fields. The `error` column rules are not known from the inputs.
- The error type (src/error.rs) has four variants: InvalidInput{name, reason}, Length{name, expected, found}, Overflow{function}, Write. The C status enum has OK, INVALID, LENGTH, OVERFLOW, NULL, INTERNAL; wasm `ShtErrorKind` has invalid, length, overflow, null, internal.
- PLAN.md has no list headed "items not in 0.1"; its nearest text is "Limits of the scope" (no map files, no plots, no threads, no cut-sky maps). A candidate in neither PLAN.md nor the specs is a D1 finding.

## Statements

Check classes: O = fresh oracle point (mpmath, 50 digits, not in tests/fixtures/); X = upstream function where available; P = property; R = read of text; C = command.

### D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | Each of these items exists in `src/` and in `pub use` of src/lib.rs: `gauss_legendre_rings`, `legendre_column`, `legendre_value`, `ring_weights`, `polar`, `Polar`, `Complex`, `ComplexVariance`, `Error`, `Float`, `MAX_DEGREE`. | PLAN.md "Functions"; src/lib.rs:41-47 | C: `grep -n 'pub use' src/lib.rs`; R |
| D1.2 | Transform scope exists: `Grid`, `Rings` (GaussLegendre, ClenshawCurtis, Fejer, DriscollHealy), `coefficient_index`, `synthesis`, `analysis`, `synthesis_at`, `synthesis_u`, `analysis_u`, `Rings::scratch_len`. | PLAN.md `transform`; spec/transform_*.yaml | C: grep; R |
| D1.3 | Rotation scope exists: `wigner_d`, `rotate`, `rotate_u`, `power_spectrum`, `power_spectrum_u`. | PLAN.md `rotation`; spec/rotation_*.yaml | C: grep |
| D1.4 | Spin scope exists: `spin_column`, `spin_value`, `spin_synthesis`, `spin_analysis`, `spin_analysis_refined`, `spin_synthesis_u`, `spin_analysis_u`, `spin_scratch_len`, `spin_coefficient_index`, `equal_area_rings`, `equal_area_pixels`, `RefineBuffers`. | PLAN.md `spin`; spec/spin_*.yaml | C: grep |
| D1.5 | Wigner scope exists: `wigner_3j`, `wigner_3j_range`, `wigner_3j_all`, `clebsch_gordan`, `gaunt`; no `_u` form exists (integer inputs). | PLAN.md `wigner3j`; spec/wigner3j.yaml | C: grep; confirm no `wigner_3j_u` |
| D1.6 | Masked scope exists: `mask_coupling`, `bin_matrix`, `bin_spectrum`, `decouple_work_len`, `decouple`, `decouple_u`, `apodised_cap`, `apodised_cap_work_len`, `apodised_cap_spectrum`; `_u` only for `decouple`. | PLAN.md `masked`; spec/masked.yaml | C: grep |
| D1.7 | Vector scope exists: `vector_work_len`, `vector_synthesis`, `gradient_field`, `vector_analysis`, `divergence`, `vertical_curl`, `laplacian`, `inverse_laplacian`, `gaussian_smooth`, `laplacian_u`, `inverse_laplacian_u`, `gaussian_smooth_u`, `VectorBuffers`, `Wind`. | PLAN.md `vector`; spec/vector_*.yaml | C: grep |
| D1.8 | Upstream names (scipy.special and FastTransforms.jl, from PROVENANCE.md; sources not available offline): each public function of the sphere/Legendre/Wigner part of those modules is in scope or is outside PLAN.md "Limits of the scope" (map files, plots, threads, cut-sky maps). Any other one is named as a finding. | PROVENANCE.md "Methods"; PLAN.md "Limits of the scope" | R; SKIPPED: upstream copy |
| D1.9 | Each spec file lists exactly the functions that `pub use` exports for its module; no exported function lacks a spec file and no spec lists a missing function. | spec/*.yaml `functions` | C: script that compares both lists |
| D1.10 | Each of the 19 spec files has `status: implemented`; none has `planned`. | spec/*.yaml | C: `grep -L '"status": "implemented"' spec/*.yaml` prints nothing |
| D1.11 | No `todo!`, `unimplemented!`, `unreachable!` stub or "not implemented" error text exists in `src/`. | AGENTS.md 4.3 | C: `grep -rn 'todo!\|unimplemented!' src/` prints nothing |
| D1.12 | Each function marked generic over `Float` in the specs compiles and runs for f32 and f64. | spec `types` | C: one call per function in a scratch test for both types |
| D1.13 | The spec signatures equal the `pub fn` signatures in `src/` (names, argument order, return type). | spec `signatures` | R: diff of the signature text |
| D1.14 | Each public function of `src/` has an entry in docs/bibliography/functions.toml and a method section in docs/methods/. | AGENTS.md 1.5 | C: `python3 -I tools/bibliography.py --check` exits 0 |
| D1.15 | The crate has `no_std`, no `unsafe` and no allocation in `src/`; its only dependency is `libm`. | PLAN.md "Design"; AGENTS.md 1.3, 4.3 | C: `grep -rn 'unsafe\|alloc' src/`; `cargo tree` |
| D1.16 | The package name is `ricemath-sht` and its version is 0.1.0. | PLAN.md status | C: `grep -n '^name\|^version' Cargo.toml` |

### D2 Formula correct

| id | statement | input | check |
|---|---|---|---|
| D2.1 | `legendre_value(m, l, x)` equals sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!) P_l^m(x) with Condon-Shortley sign, at new points with m, l from 0 to 4096, in f64 and f32, within the spec tolerance. | spec/legendre.yaml formula | O |
| D2.2 | `legendre_column(m, x, out)` has `out[i]` equal to `legendre_value(m, m+i, x)` for each i. | PLAN.md `legendre` | P |
| D2.3 | `gauss_legendre_rings(n)` gives the cosines and weights of the n-point Gauss-Legendre rule: new n values (not in fixtures, with n up to 4096) agree with the oracle. | spec/quadrature.yaml | O |
| D2.4 | `ring_weights` agrees with the oracle exact integrals for ClenshawCurtis, Fejer, DriscollHealy at ring counts not in the fixtures. | PLAN.md "Fixtures" (exact integrals) | O |
| D2.5 | `wigner_d(l, beta)` agrees with the oracle sum over factorials at new l and beta, in the convention D = e^(-i a alpha) d e^(-i b gamma). | PLAN.md "Conventions" | O |
| D2.6 | `rotate` agrees with a direct oracle rotation of random real-map coefficients at new angles alpha, beta, gamma. | spec/rotation_rotate.yaml | O |
| D2.7 | `power_spectrum` gives C_l = sum over m of |a_lm|^2 with the real-map rule (m from 0 stored, negative m by conjugate symmetry); the exact normalisation is stated in its doc and the oracle agrees. | spec/rotation_power_spectrum.yaml | O; R of the doc |
| D2.8 | `spin_value(s, m, l, theta)` equals (-1)^s sqrt((2l+1)/(4 pi)) d^l_(m,-s)(theta) for s from -2 to 2 at new points. | PLAN.md "Conventions" | O |
| D2.9 | `equal_area_rings(n_side)` gives 4 n_side - 1 rings and `equal_area_pixels` gives 12 n_side^2. Ring cosines agree with the oracle at new n_side. | spec/spin_equal_area.yaml | O; P |
| D2.10 | `synthesis_at` agrees with the oracle sum of a_lm Y_lm at new longitude and cosine; l = 0 gives a_00 * 0.2820947917738781. | spec/transform_synthesis_at.yaml | O |
| D2.11 | `synthesis` on each grid agrees with `synthesis_at` at each pixel for random coefficients. | spec/transform_grid.yaml | P |
| D2.12 | `wigner_3j` equals the oracle exact value (Racah formula, exact rational arithmetic) at new arguments; the same for `clebsch_gordan` and `gaunt`. | spec/wigner3j.yaml | O |
| D2.13 | `wigner_3j_all(j1, j2, m1, m2, out)` equals `wigner_3j` for each j3 in the range returned by `wigner_3j_range`, and the returned value is the first degree `j3_min`, as the function documentation states. | spec/wigner3j.yaml | P |
| D2.14 | `mask_coupling` agrees with the oracle matrix M(l1, l2) for a random mask spectrum at new top degrees. | spec/masked.yaml formula | O |
| D2.15 | `apodised_cap` and `apodised_cap_spectrum` agree with the oracle at new radius and width; the spectrum equals the Legendre transform of the cap profile. | spec/masked.yaml | O |
| D2.16 | `decouple` solves k * x = c: the residual of its output is below the spec tolerance for a random well-conditioned k. | spec/masked.yaml | P |
| D2.17 | `laplacian` multiplies degree l by -l(l+1)/R^2; `inverse_laplacian` divides and sets degree 0 to zero; `gaussian_smooth` multiplies by exp(-l(l+1) sigma^2 / 2) in the form the spec states. | spec/vector_laplacian.yaml | O; R |
| D2.18 | `gradient_field` and `vector_synthesis` give a field with v = grad S + r x grad T; the spin-1 coefficients are sqrt(l(l+1)) (S + iT) / R. | spec/vector_fields.yaml | O |
| D2.19 | `polar` gives amplitude sqrt(re^2 + im^2) and phase atan2(im, re) with first-order standard deviations; the example 3+4i with variance 0.01 gives 5 and 0.1. | spec/uncertainty_polar.yaml | O; P |
| D2.20 | Where upstream (scipy.special, route X) offers sph_harm, lpmv or Wigner values, `legendre_value` and `spin_value` agree with them at new points within the spec tolerance. | PROVENANCE.md | X; SKIPPED when scipy is absent |
| D2.21 | `coefficient_index(top, l, m)` is order first then degree, with m from 0, and covers 0..(top+1)(top+2)/2 without gap or repeat. | spec/transform_index.yaml | P |
| D2.22 | `spin_coefficient_index(top, l, m)` is order m from -top to top, degree from |m|, and covers the set exactly once. | spec/spin_index.yaml | P |

### D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | Each function that takes a float input returns the input error (not a panic, not NaN output) for NaN in each float argument. | PLAN.md "Design" | P: loop over all functions |
| D3.2 | The same for +infinity and -infinity in each float argument. | PLAN.md "Design" | P |
| D3.3 | Zero, negative zero, a negative value, a subnormal and `f64::MAX`/`f32::MAX` for each float argument give either a valid result with finite values or an error that names the argument; none panics. | PLAN.md "Design" | P |
| D3.4 | `legendre_value` at x = -1 and x = 1 is finite and exact for m > 0 (value 0); a cosine outside -1..=1 gives the input error. | spec/legendre.yaml range_note | P |
| D3.5 | `legendre_value` with a result below the float range gives 0, and for degree 4096 and m near 4096 in f32 the result is 0, not NaN or a subnormal error. | spec/legendre.yaml range_note | P |
| D3.6 | `legendre_value` at degree above `MAX_DEGREE` is an error; at `MAX_DEGREE` it is accurate. | src/lib.rs `MAX_DEGREE` | P; O |
| D3.7 | `gauss_legendre_rings` with 0 and 1 ring, and with a count above the limit, gives errors named by the input rules; a failed call leaves `cosines` and `weights` unchanged. | PLAN.md "Design" | P |
| D3.8 | `ring_weights` below the minimum ring count of each family gives an error; at the minimum it gives a correct rule (three-ring Clenshaw-Curtis weight 4/3). | spec/rings.yaml range_note | P |
| D3.9 | `wigner_d(l, beta)` accepts only `out.len() == (2l+1)^2`; beta = 0, pi, -pi, 2 pi and a very large finite beta give finite values with unit orthogonality. | spec/rotation_wigner_d.yaml range_note | P |
| D3.10 | `rotate` with alpha = beta = gamma = 0 returns the input bits (or within 1 ulp); an imaginary part at m = 0 that is not zero gives an error. | spec/transform_grid.yaml range_note | P |
| D3.11 | `power_spectrum_u` names `top`, `coefficients`, `out`, `std_dev`, `uncertainty` or `noise_bias` in each error. | spec/rotation_power_spectrum.yaml | P |
| D3.12 | `std_dev` with a negative value, NaN or infinity gives an input error naming `std_dev` in each `_u` function; a full-length `std_dev` works in each `_u` function; a one-value `std_dev` also works except in `decouple_u`, which needs one value per input and answers `Length` naming `std_dev` otherwise. | PLAN.md "Uncertainty" | P |
| D3.13 | A `std_dev` of zeros gives an uncertainty of exactly zero, and the value part of `f_u` has the same bits as `f`, for each of the 10 `_u` functions (`synthesis_u`, `analysis_u`, `rotate_u`, `power_spectrum_u`, `spin_synthesis_u`, `spin_analysis_u`, `laplacian_u`, `inverse_laplacian_u`, `gaussian_smooth_u`, `decouple_u`). | PLAN.md "Uncertainty" | P: bit compare |
| D3.14 | `spin_value` with spin outside -2..=2 gives the input error; spin 0 equals the scalar harmonics; |m| above the degree is an error or 0 as the spec states. | spec/spin_value.yaml range_note | P |
| D3.15 | `equal_area_rings(0)` and `equal_area_pixels(0)` give an error; `equal_area_pixels` of a huge n_side gives `Error::Overflow`. | spec/spin_equal_area.yaml; PLAN.md "Design" | P |
| D3.16 | `spin_coefficient_index` with |m| above l gives an error. `coefficient_index` with m > l or l > top gives an error. | spec/spin_index.yaml; spec/transform_index.yaml | P |
| D3.17 | `wigner_3j` and relatives: forbidden combinations (triangle rule, m1+m2+m3 != 0, |m| > j, odd j1+j2+j3 with zero m) give 0; j1, j2 up to 1023 and j3 up to 2046 work; larger values give an error. | spec/wigner3j.yaml range_note | P |
| D3.18 | `wigner_3j_all` with a too short `out` gives `Length` with the expected size; a failed call leaves `out` unchanged. | PLAN.md "Design" | P |
| D3.19 | `mask_coupling` rejects top above 1023, and `apodised_cap_spectrum` rejects top above 2046. `decouple` with a singular matrix gives an error, not NaN. | spec/masked.yaml range_note | P |
| D3.20 | `apodised_cap` at theta = 0, theta = radius, theta = radius + width and theta = pi gives 1, the edge values and 0 as the profile defines; width = 0 does not divide by zero. | spec/masked.yaml | P |
| D3.21 | `laplacian`, `inverse_laplacian`, `gaussian_smooth` reject radius <= 0 (and sigma < 0) with the input error; `inverse_laplacian` sets degree 0 to zero. | spec/vector_laplacian.yaml range_note | P |
| D3.22 | `polar` returns an error where the value is zero within its uncertainty; amplitude near the float maximum does not overflow to infinity without an `Overflow` error. | spec/uncertainty_polar.yaml range_note | P |
| D3.23 | Each variant of `Error` (InvalidInput, Length, Overflow, Write) is reachable from a public call. `Write` is reachable only through `Display` into a failing writer; if no public call gives it, it is a finding. | src/error.rs | P: one call per variant |
| D3.24 | f32 loss: for each function with published f64 coefficients, an f32 call with arguments where an f32-only computation overflows or loses all digits gives the correct f32 value (rounded once from f64) or an error, not Inf or NaN. | AGENTS.md; owner decision D45 | P; O |
| D3.25 | The regime changes named in the specs (the exponent scaling by 2^256 in `legendre`, the three-term recurrence in wigner_3j classical region and its edge, ring-count minima) are each reached by a test point on both sides of the switch, with equal accuracy. | spec/legendre.yaml formula; spec/wigner3j.yaml formula | O: points at each side |
| D3.26 | No function panics for any input: a fuzz run of 100000 random argument sets over every public function ends with no panic. | PLAN.md "Design" | P: fuzz |
| D3.27 | At top = 0 and top = 1, each transform, rotation, spin and vector function works or gives a named error. | PLAN.md | P |
| D3.28 | `rotate` and `power_spectrum` with top at the largest degree the plan states (4096 in f64; 1024 if the documents say so) keep their accuracy; the documents state the limit that holds. | PLAN.md "Limits of the scope" | O; R |

### D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | Weights of each ring family sum to 2 within 4 ulp; Gauss-Legendre weights are positive; cosines are in -1..1 and in order. | spec/quadrature.yaml | P |
| D4.2 | An n-point Gauss-Legendre rule integrates polynomials to degree 2n-1 exactly within rounding; Clenshaw-Curtis, Fejer and Driscoll-Healy integrate band-limited maps as the family rule says. | spec/rings.yaml | P |
| D4.3 | Orthonormality: the sum over rings of w_i of Y_lm Y_l'm equals delta (l, l') on the Gauss-Legendre grid for l, l' up to top. | PLAN.md "Conventions" | P |
| D4.4 | Addition theorem: the sum over m of Y_lm(x)^2 equals (2l+1)/(4 pi) for each degree. | spec/legendre.yaml validation | P |
| D4.5 | Round trip: `analysis(synthesis(a)) = a` within the tolerance on the Gauss-Legendre grid, and on each equiangular grid with its rule. | spec/transform_grid.yaml | P |
| D4.6 | Parseval: the sum of C_l (2l+1) over degrees equals the mean square of the map times 4 pi. | PLAN.md "Functions" | P |
| D4.7 | Wigner d: orthogonal for each beta; d(beta) d(-beta) = identity; d^l_(ab)(beta) = (-1)^(a-b) d^l_(ba)(beta) = d^l_(-b,-a)(beta); d(0) = identity; d(pi) is the reversal with sign. | PLAN.md "Conventions" | P |
| D4.8 | Rotation: `rotate` by (alpha, beta, gamma) followed by the inverse rotation gives back the input; two rotations about z add their angles; rotation preserves `power_spectrum` per degree and does not move power between degrees. | spec/rotation_rotate.yaml | P |
| D4.9 | Real-map symmetry: after `rotate`, the stored m = 0 coefficients have zero imaginary part. | spec/rotation_rotate.yaml range_note | P |
| D4.10 | Wigner 3j symmetries: even permutation of columns keeps the value, odd permutation gives (-1)^(j1+j2+j3); sign change of all m gives the same factor; known values (for example (1 1 0; 0 0 0) = -1/sqrt 3). | spec/wigner3j.yaml | P; O |
| D4.11 | Wigner 3j orthogonality: sum over m1, m2 of (2 j3 + 1) 3j 3j = delta; sum over j3 of (2 j3 + 1) f^2 = 1 for the family. | spec/wigner3j.yaml formula | P |
| D4.12 | Clebsch-Gordan orthogonality in both indices; Gaunt coefficient equals the integral of three Y_lm over the sphere (oracle quadrature) and vanishes for odd l1+l2+l3. | spec/wigner3j.yaml | P; O |
| D4.13 | Mask coupling with the mask 1 (only W(0) non-zero) gives the identity matrix; the matrix has the symmetry (2 l2 + 1) M(l1, l2) = (2 l1 + 1) M(l2, l1); each row sum matches the mask power. | spec/masked.yaml validation | P |
| D4.14 | `decouple(mask_coupling(w), mask_coupling(w) * c)` returns c; `bin_spectrum` of a constant spectrum is the constant; `bin_matrix` rows have unit weight per bin. | spec/masked.yaml | P |
| D4.15 | `apodised_cap` is non-increasing in theta, equals 1 inside the cap and 0 outside, and is continuous at the edges. | spec/masked.yaml | P |
| D4.16 | Equal-area grid: all pixels have equal area (4 pi / (12 n_side^2)); the rings are symmetric about the equator; total pixel count equals the sum of ring lengths. | spec/spin_equal_area.yaml | P |
| D4.17 | Spin zero: `spin_synthesis` and `spin_analysis` with spin 0 equal the scalar transform on the same grid. | spec/spin_value.yaml validation | P |
| D4.18 | Spin analysis of a synthesis returns the coefficients with a measured error; `spin_analysis_refined` with more iterations has a non-increasing error. | spec/spin_transform.yaml validation | P |
| D4.19 | Spin harmonics: conjugation (s, m) to (-s, -m) with sign (-1)^(s+m); the spin-s lowering relation links neighbouring s. | PLAN.md "Conventions" | P |
| D4.20 | Vector fields: the curl of a pure gradient is zero and the divergence of a pure curl is zero, both within tolerance; solid-body rotation has divergence 0 and the expected vertical curl. | spec/vector_fields.yaml | P |
| D4.21 | `inverse_laplacian(laplacian(a))` equals a with degree 0 zeroed; `gaussian_smooth` with sigma 0 is the identity and with larger sigma has non-increasing power per degree. | spec/vector_laplacian.yaml | P |
| D4.22 | Uncertainty is exact for linear transforms: `synthesis_u`, `analysis_u`, `rotate_u`, `spin_*_u`, `laplacian_u` equal the direct sum var(y_k) = sum (A_kj s_j)^2 within tolerance. | PLAN.md "Uncertainty" | P |
| D4.23 | Uncertainty scales: scaling `std_dev` by c scales the uncertainty by c (or by c^2 for variances) exactly; the covariance matrix 2x2 of each complex output is positive semi-definite. | PLAN.md "Uncertainty" | P |
| D4.24 | Non-linear `power_spectrum_u` agrees with a fixed-seed Monte Carlo run within its sampling error; the noise bias equals the sum of the variances per degree. | PLAN.md "Uncertainty" | S |
| D4.25 | Determinism: each function gives the same bits in two runs and on two platforms (libm only); f32 results equal the f64 result rounded to f32 within 1 ulp where the f32 rule says the computation is in f64. | PLAN.md "Design" | P |
| D4.26 | Limits: legendre_value goes to 0 when l-m grows beyond range; smoothing goes to the monopole as sigma grows; `polar` standard deviation goes to 0 as variance goes to 0. | spec formulas | P |

### D5 Bindings agree

Surfaces present on the base: C (capi/, header capi/include/ricemath_sht.h), wasm (wasm/), Go pure (go/), Go cgo (go/cgo/), Python ctypes (python/pyrmathsht/). Other directories (ada/, perl/, csharp/, r/, matlab/, excel/, ...) are present but are not listed in the row text; check them as extras only. A binding absent from the base, or a function an open binding row will add, is not a finding.

| id | statement | input | check |
|---|---|---|---|
| D5.1 | C: the header declares an `rm_sht_<name>` and an `rm_sht_<name>_f32` function for each of the Rust functions in D1.1 to D1.7 (non-generic ones: `status`, `grid_scratch_len`, the `*_work_len` and `*_scratch_len`, `*_index` have a form too). | capi/include/ricemath_sht.h | C: grep function names, compare to `pub use` |
| D5.2 | C: the status enum has OK=0, INVALID=1, LENGTH=2, OVERFLOW=3, NULL=4, INTERNAL=5; each Rust `Error` variant maps to one code (InvalidInput to INVALID, Length to LENGTH, Overflow to OVERFLOW, Write to INTERNAL or a stated code); a null pointer gives NULL, never a crash. | capi/include/ricemath_sht.h:9-10 | C: call each with a bad argument |
| D5.3 | C: the argument name of the error is retrievable (status text or last error), or the doc says it is not. | header doc | R |
| D5.4 | wasm: `index.d.ts` exports a JavaScript name for each function (camel case: `gaussLegendreRings`, `legendreColumn`, `legendreValue`, `ringWeights`, `coefficientIndex`, `synthesisAt`, `synthesis`, `analysis`, `wignerD`, `rotate`, `powerSpectrum`, `spinColumn`, `spinValue`, `equalAreaRings`, `equalAreaPixels`, `spinCoefficientIndex`, `spinSynthesis`, `spinAnalysis`, `spinAnalysisRefined`, `polar`, `gradientField`, `divergence`, `verticalCurl`, `laplacian`, `inverseLaplacian`, `gaussianSmooth`, `vectorSynthesis`, `vectorAnalysis`, `wigner3j`, `wigner3jRange`, `wigner3jAll`, `clebschGordan`, `gaunt`, `maskCoupling`, `binMatrix`, `binSpectrum`, `decouple`, `apodisedCap`, `apodisedCapSpectrum`, `gridScratchLen`, `spinScratchLen`); `_u` forms are offered through an optional `stdDev`. A Rust function with no wasm name is named as a finding unless an open row adds it (examples: `vectorWorkLen`, `decoupleWorkLen`, `apodisedCapWorkLen`). | wasm/js/index.d.ts | C: `grep -o 'export function [a-zA-Z0-9]*' wasm/js/index.d.ts`; compare |
| D5.5 | wasm: `ShtError` has `kind` in invalid, length, overflow, null, internal, and `argument` and `reason`; each C status maps to one kind. | wasm/js/index.d.ts:2-9 | C: node script with a bad call per kind |
| D5.6 | wasm: both f32 and f64 are reachable (a type argument or the `_f32` exports of the module). | wasm/src/f32_api.rs, f64_api.rs (names only) | C: node script |
| D5.7 | Go pure: an exported Go name exists for each Rust function (for example `GaussLegendreRings`, `LegendreColumn`, `RingWeights`, `Synthesis`, `Analysis`, `SynthesisU`, `WignerD`, `Rotate`, `RotateU`, `PowerSpectrum`, `SpinColumn`, `SpinSynthesis`, `SpinAnalysisRefined`, `NewPolar`, `VectorSynthesis`, `GradientField`, `Divergence`, `VerticalCurl`, `Laplacian`, `InverseLaplacian`, `GaussianSmooth` and `_U` forms, `Wigner3j`, `Wigner3jRange`, `Wigner3jAll`, `ClebschGordan`, `Gaunt`, `MaskCoupling`, `BinMatrix`, `BinSpectrum`, `DecoupleWorkLen`, `Decouple`, `DecoupleU`, `ApodisedCap`, `ApodisedCapWorkLen`, `ApodisedCapSpectrum`); generic over float32 and float64. | go/*.go | C: `grep -n '^func [A-Z]' go/*.go` vs `pub use`; go test has a name check |
| D5.8 | Go pure: errors have a type with the variants of the Rust `Error` and the argument name; each Rust error case maps to one Go error. | go/errors.go | C: `go test ./...` in go/; R |
| D5.9 | Go cgo: exported names cover the C library: the list on the base is the scalar, rotation, spin and polar functions with `F32` forms. The vector, wigner3j and masked functions are absent from `go/cgo/shtcgo.go` on the base; each is named as a gap unless an open row adds it. | go/cgo/shtcgo.go | C: `grep -n '^func [A-Z]' go/cgo/shtcgo.go` |
| D5.10 | Python ctypes: `pyrmathsht` has one Python function for each Rust function (names in D5.1); the `_u` forms are given by the optional `std_dev` argument and by `*_u` aliases; the f32 forms are reachable; the `Grid` class exists. Functions that exist in the C header and not in `__init__.py` (for example `laplacian_u`, `gaussian_smooth_u`, `decouple_u` as separate names) are named with the way they are reached. | python/pyrmathsht/__init__.py | C: `grep -n '^def ' python/pyrmathsht/__init__.py` |
| D5.11 | Python: each C status maps to a Python exception class or code that names the argument; a null or bad pointer cannot be built from Python input. | python/pyrmathsht/_ffi.py | C: python script with a bad call per variant |
| D5.12 | Replay: each of the five surfaces replays the 4 fixture files in tests/fixtures/ (values.tsv, vector.tsv, wigner.tsv, masked.tsv) for the functions it exposes, in f64 and f32 where it exposes both, within the route tolerance of the Rust tests. | PLAN.md "Fixtures" | C: each binding's test command from tools/gate.sh |
| D5.13 | Each surface gives the same bits (or the same value within 1 ulp where the rounding path differs) as the Rust call for 10 new oracle points per function. | owner plan 13 and 41 | O: scratch script |
| D5.14 | Each binding's version equals the crate version 0.1.0. | Cargo.toml; go/ and python/ files | C: grep version fields |
| D5.15 | Buffer rules agree: for each binding, a wrong-length buffer gives the Length error with the same expected size as Rust. | PLAN.md "Design" | P |
| D5.16 | Docs for each binding (docs/c-api.md, docs/go.md, README of wasm and python) name the same function list as the code. | docs/*.md | R; C: Go test `TestDocsGoNamesEveryFunction` is named in the Go files |

### D6 Docs

| id | statement | input | check |
|---|---|---|---|
| D6.1 | Each public item of `src/lib.rs` has a doc comment with its rule, its errors, units, valid range and a citation or "no paper read" text. | AGENTS.md 4.2; spec `citations` | R; C: `cargo doc` with `missing_docs` denied |
| D6.2 | Each public function has one example that compiles and runs as a doctest. | AGENTS.md 4.2 | C: `cargo test --doc` |
| D6.3 | Each doc comment states the f32 rule: formulas with published f64 coefficients compute in f64 and round once; general algorithms and types use the caller's type; the doc says which applies. | owner decision D45 | R |
| D6.4 | Each doc states whether the function leaves `out` unchanged on error. | PLAN.md "Design" | R |
| D6.5 | Citations are real: each spec citation with `read: none` is a known gap; the spec locators of the specs that cite a paper (`legendre`, `rings`, `rotation_rotate`, `rotation_wigner_d`, `spin_equal_area`, `spin_value`, `transform_grid`, `transform_synthesis_at`) are given (a section or a formula number) or are named as missing. | spec/*.yaml `citations` | R; C: `grep -c '"locator": "missing"' spec/*.yaml` |
| D6.6 | Docs are in short simple sentences (ASD-STE100) and name no build machine, no development branch and no person other than the copyright holder and cited authors. | AGENTS.md 1.4, 4.6 | C: grep of the repository for absolute paths and branch names |
| D6.7 | docs/methods/ has a section for each function; docs/bibliography/functions.toml has an entry for each; the check passes. | AGENTS.md 1.5 | C: `python3 -I tools/bibliography.py --check` |
| D6.8 | README.md lists the function list of 0.1 and equals PLAN.md "Functions"; the PLAN.md sentences that call a binding "later" are outdated and are named as doc findings. | PLAN.md "Rows" 6; README.md | R |
| D6.9 | The 4096 / 1024 degree limit: README, docs and PLAN.md say one and the same limit, and it is the limit at which the tests pass. | PLAN.md "Limits of the scope" | R; O |
| D6.10 | Performance numbers for top degree 255, 1023 and 4095 are reported in docs/ (benchmarks.md) and are not a pass condition. | PLAN.md "Conventions and measurements" | R |
| D6.11 | CHANGELOG.md names each function of the 0.1.0 release. | AGENTS.md 3.1 | R |

### D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | Each fixture row of tests/fixtures/*.tsv comes from the oracle (tools/oracle/gen_*.py) and none from the crate; the generator does not call the crate; MANIFEST agrees with the files. | AGENTS.md 2.1, 2.3 | C: regenerate to a scratch folder and compare; R of the generator imports |
| D7.2 | No tolerance in a test is wider than the spec or PLAN.md allows; each tolerance has a stated reason. | spec `validation` | R: grep tolerance constants against specs |
| D7.3 | No test is ignored (`#[ignore]`, skipped Go, Python or node test) without a reason text. | AGENTS.md | C: `grep -rn '#\[ignore\]\|t.Skip\|pytest.skip' tests go python wasm capi` |
| D7.4 | Each function with a fixture function name in the specs is replayed in both f32 and f64, and an error row of the fixture is checked as an error, not skipped. | spec `fixture`, `types` | R; C: count of rows per function |
| D7.5 | Functions with `fixture: none` (`new`, `spin_transform`, `transform_grid`, `transform_index`, `spin_index`) are covered by property tests named in their specs, and each named test file exists. | spec `validation` | C: `ls` of each named test file |
| D7.6 | Each spec `validation` `test` file exists in `tests/`, and each route in it (O, P, S, X) has a matching test function. | spec `validation` | C: script over the 19 specs |
| D7.7 | Mutation check: a deliberate wrong sign or off-by-one in 10 sampled functions makes at least one test fail. | SVERIF plan 43 | C: manual mutation in a scratch copy; SKIPPED when `cargo-mutants` is absent |
| D7.8 | New tests of the crate run under 1 minute in total; the gate has no network step. | owner rules; AGENTS.md 4.4 | C: `time bash tools/gate.sh` and a grep for network tools |
| D7.9 | The gate's last line is `GATE GREEN` and its exit code is 0 on the base. | AGENTS.md 4.4 | C: `bash tools/gate.sh` with run-local temporary and cache folders |
| D7.10 | Monte Carlo tests use a fixed seed and the stated sample count; the tolerance is a stated multiple of the sampling error. | PLAN.md "Uncertainty" | R |
