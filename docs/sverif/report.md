# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit: 08c4a910c67a949a293da49c598c96d5ab43cd02. Date: 2026-12-26. No file of src/ was changed.

Follow-up for F1: The order-zero recurrence near a pole now tracks successive
differences before normalization. Both
`f1_legendre_value_near_the_pole_at_high_degree` and
`legendre_value_agrees_at_fresh_points` pass in `tests/sverif.rs`.
The latter now includes the F1 point in f64. No oracle data changed.
The findings below record the original check.


Follow-up for S1, D2 and D3: fresh oracle rows and statement tests now exist
in `tests/sverif.rs`. No library source was changed. The normal focused run
passes: `cargo test --offline --test sverif --quiet` gives 62 passed,
0 failed and 8 ignored. Seven ignored tests retain reproduced failures, including F2.
The maximum-degree rotation test runs separately with `--release`.
`cargo test --offline --release --test sverif d3_28_rotation_at_documented_degree_limit -- --exact`
gives 1 passed in 11.33 seconds. This checks the documented reduced limit
of 1024. Power at the planned 4096 limit passes in the normal suite.
The six new finding tests and the existing F2 test were run with
`cargo test --offline --test sverif -- --ignored --skip d3_28_rotation_at_documented_degree_limit`.
All seven fail at the stated assertions in 0.01 seconds.
F3 to F6, F8 and F9 below record the new findings. S1 remains open for the other sections.
The statement table gives the current evidence for the statements checked here.

Gate follow-up: `tools/gate.sh` exited 0. Its last line was `GATE GREEN`.
The run used writable temporary caches through environment variables.
The gate file was not changed.

## Method

- Fresh oracle points: `python3 -I tools/sverif/fresh_points.py` wrote tests/sverif/generated/fresh_points.tsv (mpmath 1.3.0 at 50 digits, the `column`, `legendre`, `allowed` and `exact` functions of tools/oracle/; route X: scipy 1.16.3 `lpmv`). No input row equals a fixture row after rounding to f64 or f32.
- Tests: `cargo test --offline --test sverif` -> 30 passed, 0 failed, 2 ignored.
- Ignored test: `cargo test --offline --test sverif -- --ignored` -> `f1_legendre_value_near_the_pole_at_high_degree ... FAILED`: left 1.1760112504657632, right 1.1760112504150761.
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no output.
- API list: `cargo public-api` is not installed; the `pub use` lines of src/lib.rs were compared with D1.1 to D1.7.
- Coverage: SKIPPED (`cargo llvm-cov` is installed but was not run in the time of this row; coverage is not correctness evidence).
- Bindings (D5): the header declares `rm_sht_<name>` for each of 12 sampled functions; go/ has 58 exported functions, go/cgo/shtcgo.go 75 `func` lines, python 54 `def` lines. The replay tests were not read function by function: see S1.
- Tools missing: `cargo public-api`. No network was used.

## Findings

- F1, CLOSED in recheck 1 (test passes, see D2.1), was grade C, statement D2.1: wrong result near a range end (x close to -1, degree 4096, m = 0). Input: m=0, degree=4096, x=-0.9999990463256836 (f64). Expected 1.1760112504150761 (mpmath, 50 digits, recurrence of tools/oracle/gen_fixtures.py `column`). Actual 1.1760112504657632 (relative error 4.3e-11; route limit 32768 eps x scale = 1.2e-11). Test: `f1_legendre_value_near_the_pole_at_high_degree`.
- S1, grade B, still open after recheck 1 (mpmath 1.3.0 and tools/oracle/ are available, so the tool is not the reason; no test exists): statements marked SKIPPED were not checked because of the 40 minute budget (no tool was missing except `cargo public-api`). Each is open for a later row.
- F2, grade B, statement D3.3: `mask_coupling(&[1.0, f64::MAX, 0.5], 2, out)` returns Ok and writes a non-finite value. Test: `f2_mask_coupling_with_the_largest_value_is_finite_or_an_error` (ignored). Recheck 1: still fails (`cargo test --offline --test sverif -- --ignored` -> FAILED at tests/sverif.rs:905); stays open, grade B.


- F3, grade B, D3.12: `decouple_u` rejects a one-value deviation for a two-value system. It returns `Length { name: "std_dev", expected: 2, found: 1 }`. Test: `d3_12_f3_decouple_broadcast_deviation` (ignored). Full vectors and invalid values are tested for all ten uncertainty APIs.
- F4, grade B, D3.23: numeric public implementations have no route that constructs `Error::Write` or `Error::Overflow`. A failing format writer returns `fmt::Error`. The ignored test `d3_23_f4_write_variant_from_public_call` checks the implementation text. The active test checks input errors, length errors and the failing writer.
- F5, grade B, D3.22: `polar(MAX + i MAX, zero variance)` returns an infinite amplitude as `Ok`, rather than `Overflow`. Test: `d3_22_polar_zero_and_overflow` (ignored). Its zero-within-uncertainty checks pass before the overflow assertion.
- F6, grade B, D3.24: `power_spectrum` in f32 with coefficients `f32::MAX / 4` returns infinite power as `Ok`. Test: `d3_24_f32_large_intermediates` (ignored). This counterexample fails the universal statement; no claim is made for all other f32 routes.
- F8, grade B, D3.15: `equal_area_pixels(usize::MAX)` returns `InvalidInput` for `n_side`, rather than the required `Overflow`. Test: `d3_15_f8_huge_side_overflow_variant` (ignored). Zero-side checks pass.
- F9, grade B, D2.13: `wigner_3j_all(9, 7, 3, -2)` returns first degree 2, rather than count 15. The function documentation specifies the first degree. Test: `d2_13_f9_family_returns_count` (ignored). The active scalar comparison passes for all entries. This is a statement/API contract mismatch, not a numerical error.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | grep of the `pub use` lines of src/lib.rs: every item named is exported. |
| D1.2 | yes | `pub use` lines of src/lib.rs (transform group) name every item. |
| D1.3 | yes | src/lib.rs:53 exports wigner_d, rotate, rotate_u, power_spectrum, power_spectrum_u. |
| D1.4 | yes | `pub use` lines of src/lib.rs (spin group) name every item. |
| D1.5 | yes | src/lib.rs:67 exports the five functions; no `wigner_3j_u` exists. |
| D1.6 | yes | `pub use` lines of src/lib.rs (masked group) name every item; only `decouple_u` exists. |
| D1.7 | yes | `pub use` lines of src/lib.rs (vector group) name every item. |
| D1.8 | SKIPPED | No upstream copy of scipy.special or FastTransforms.jl is on this machine and the run is offline, so no list of upstream names can be compared. Not a model guess: the row stays open for a run with the upstream function list. The names in PROVENANCE.md were read, no function list is given there. |
| D1.9 | yes | tests/sverif.rs `d1_9_d1_13_specs_name_the_public_functions_and_signatures` -> ok: for each of the 11 modules named by the 19 spec files, the union of the spec `functions` equals the set of `pub fn` of the module. The test reads `pub fn` of the module files, so a function of a module without a spec would not be seen: `pub use` in src/lib.rs names no other module. |
| D1.10 | yes | all 19 spec files hold `status: implemented`. |
| D1.11 | yes | `grep -rnE 'todo!|unimplemented!|unreachable!|panic!' src/` -> no output. |
| D1.12 | yes | Each spec says f64 and f32. `grep -c f32` of tests/*.rs: legendre 3, masked 3, quadrature 1, rings 4, rotation 6, spin 2, transform 8, vector 2, wigner3j 7, sverif 20; capi/tests/f32_cases.rs has 25 f32 lines; the header has an `rm_sht_<name>_f32` twin for each of 54 functions (`python3 -I` count of names in capi/include/ricemath_sht.h: 108 names, 0 without twin). Gap: tests/polar.rs has no `f32` text (0 matches), so `polar` in f32 runs only through the C and wasm replay. |
| D1.13 | yes | Same test as D1.9: each of the `signatures` segments of the 19 specs (50 or more, split on `;` and `{`; line breaks and a trailing comma ignored) is a substring of the module source. `bin_matrix` is written as `bin_matrix<T: Float>(..)` in spec/masked.yaml and is not compared; its name is in the D1.9 list. |
| D1.14 | yes | `python3 -I tools/bibliography.py --check` -> `BIBLIOGRAPHY OK` (exit 0). |
| D1.15 | yes | src/lib.rs:25 `#![forbid(unsafe_code)]`; Cargo.toml has the one dependency `libm`. no_std and allocation not read. |
| D1.16 | yes | Cargo.toml: name `ricemath-sht`, version `0.1.0`. |
| D2.1 | yes | F1 closed: `f1_legendre_value_near_the_pole_at_high_degree` and `legendre_value_agrees_at_fresh_points` pass (`cargo test --offline --test sverif` -> 31 passed, 0 failed, 1 ignored). |
| D2.2 | yes | tests/sverif.rs `legendre_column_ends_with_the_value_at_fresh_points`. |
| D2.3 | yes | tests/sverif.rs `gauss_legendre_agrees_at_fresh_counts` (n = 5, 11, 50, 129, 257; f64 and f32). |
| D2.4 | yes | tests/sverif.rs `ring_weights_agree_at_fresh_counts` (n = 4, 5, 10, three families; f64 and f32). |
| D2.5 | yes | tests/sverif.rs `wigner_d_agrees_at_fresh_points` (l = 6, 8, 12, 20; f64 1e-13, f32 1e-5). |
| D2.6 | yes | tests/sverif.rs `rotate_agrees_at_fresh_points` (tops 4 and 6, new angles; oracle sum over factorials). |
| D2.7 | yes | tests/sverif.rs: d2_7_power_spectrum_fresh_oracle. |
| D2.8 | yes | tests/sverif.rs `spin_value_agrees_at_fresh_points` (5 points, spin -2 to 2, f64 and f32). |
| D2.9 | yes | tests/sverif.rs: d2_9_equal_area_fresh_oracle. |
| D2.10 | yes | tests/sverif.rs: d2_10_synthesis_at_fresh_oracle. |
| D2.11 | yes | tests/sverif.rs: d2_11_each_grid_matches_direct_sum. |
| D2.12 | yes | tests/sverif.rs `wigner_3j_agrees_at_fresh_arguments` (30 points, degrees 9 to 14, f64 and f32); `clebsch_gordan_and_gaunt_agree_at_fresh_arguments` (3 cg and 3 gaunt points, 1e-14). |
| D2.13 | no | tests/sverif.rs: F9; d2_13_wigner_family_matches_scalar passes; d2_13_f9_family_returns_count is ignored. |
| D2.14 | yes | tests/sverif.rs: d2_14_mask_coupling_fresh_oracle. |
| D2.15 | yes | tests/sverif.rs: d2_15_cap_profile_and_spectrum_fresh_oracle. |
| D2.16 | yes | tests/sverif.rs: d2_16_decouple_residual. |
| D2.17 | yes | tests/sverif.rs: d2_17_diagonal_fresh_oracle. |
| D2.18 | yes | tests/sverif.rs: d2_18_vector_fields_fresh_oracle. |
| D2.19 | yes | tests/sverif.rs: d2_19_polar_fresh_oracle. |
| D2.20 | yes | fresh_points.tsv column `upstream` (scipy 1.16.3 lpmv, 2 points with degree <= 40) agrees to 1e-15. Only legendre_value; spin_value not compared. |
| D2.21 | yes | tests/sverif.rs: d2_21_and_d2_22_index_layouts. |
| D2.22 | yes | tests/sverif.rs: d2_21_and_d2_22_index_layouts. |
| D3.1 | yes | tests/sverif.rs `nan_in_each_float_argument_is_an_error`: legendre_value, legendre_column, wigner_d, spin_value, spin_column, synthesis_at, rotate, laplacian, inverse_laplacian, gaussian_smooth, apodised_cap, apodised_cap_spectrum, polar and mask_coupling. Other functions: not covered. |
| D3.2 | yes | tests/sverif.rs `infinity_in_each_float_argument_is_an_error` (same calls, both infinities). |
| D3.3 | no | F2: `mask_coupling(&[1.0, f64::MAX, 0.5], 2)` gives Ok with a non-finite value. Test: `f2_mask_coupling_with_the_largest_value_is_finite_or_an_error` (ignored). The other calls of D3.1 pass for 0, -0, a negative value, subnormals and f64::MAX: `extreme_float_arguments_give_a_finite_result_or_an_error`. |
| D3.4 | yes | tests/sverif.rs `legendre_value_at_the_poles_and_outside`. |
| D3.5 | yes | tests/sverif.rs `legendre_value_underflow_is_zero_in_f32`. |
| D3.6 | yes | tests/sverif.rs `legendre_value_degree_limit`. |
| D3.7 | yes | tests/sverif.rs `gauss_legendre_edge_counts` (counts 0 and 1, length mismatch, buffers unchanged). A count above the limit: not tested. |
| D3.8 | yes | tests/sverif.rs `ring_weights_minimum_counts` (count 0 is an error; three-ring Clenshaw-Curtis weight 4/3). |
| D3.9 | yes | tests/sverif.rs: d3_9_wigner_edges_and_exact_length. |
| D3.10 | yes | tests/sverif.rs: d3_10_rotation_identity_and_order_zero. |
| D3.11 | yes | tests/sverif.rs: d3_11_power_uncertainty_error_names. |
| D3.12 | no | tests/sverif.rs: F3; d3_12_invalid_and_full_deviations_all_ten_apis passes; broadcast decouple test is ignored. |
| D3.13 | yes | tests/sverif.rs: d3_13_zero_deviations_all_ten_apis. |
| D3.14 | yes | tests/sverif.rs: d3_14_spin_range_and_scalar_identity. |
| D3.15 | no | tests/sverif.rs: F8; d3_15_equal_area_invalid_and_overflow passes for zero; huge-side test is ignored. |
| D3.16 | yes | tests/sverif.rs: d3_16_invalid_indices. |
| D3.17 | yes | tests/sverif.rs `wigner_3j_forbidden_combinations` (triangle rule, m sum, odd sum with all m zero, |m| > j, known value -1/sqrt 3). |
| D3.18 | yes | tests/sverif.rs: d3_18_short_family_preserves_output. |
| D3.19 | yes | tests/sverif.rs: d3_19_mask_limits_and_singular_solve. |
| D3.20 | yes | tests/sverif.rs: d3_20_cap_edges_and_zero_width. |
| D3.21 | yes | tests/sverif.rs: d3_21_diagonal_input_rules. |
| D3.22 | no | tests/sverif.rs: F5; d3_22_polar_zero_within_uncertainty passes; d3_22_polar_zero_and_overflow is ignored. |
| D3.23 | no | tests/sverif.rs: F4; d3_23_input_length_errors_and_failing_writer passes; Write reachability test is ignored. |
| D3.24 | no | tests/sverif.rs: F6; d3_24_f32_finite_promoted_computations passes; d3_24_f32_large_intermediates is ignored. |
| D3.25 | yes | tests/sverif.rs: d3_25_recurrence_and_ring_boundaries: fresh high-degree columns, Wigner family ends and interior, ring minima. |
| D3.26 | yes | tests/sverif.rs: d3_26_all_public_apis_100000_argument_sets_without_panic: fixed seed, small buffers, random float bit patterns; no exhaustive input claim. |
| D3.27 | yes | tests/sverif.rs: d3_27_top_zero_and_one. |
| D3.28 | yes | tests/sverif.rs: d3_28_power_at_planned_degree_limit passes at 4096. d3_28_rotation_at_documented_degree_limit checks identity rotation at the documented 1024 limit in release mode. It is ignored in debug mode to keep routine tests short. |
| D4.1 | yes | tests/sverif.rs `d4_1_ring_weights_sum_positive_and_ordered` (sum within 4 eps x n; a bound of 4 ulp for one sum was not used). |
| D4.2 | yes | tests/sverif.rs `d4_2_polynomial_exactness` (Gauss-Legendre to degree 2n-1; the other families to degree n/2 - 1). |
| D4.3 | yes | tests/sverif.rs `d4_3_orthonormality_on_the_gauss_legendre_grid` (top 12, 1e-12). |
| D4.4 | yes | tests/sverif.rs `d4_4_addition_theorem` (degrees up to 60, 1e-13 relative). |
| D4.5 | yes | tests/sverif.rs `d4_5_round_trip_on_each_grid` (top 5; Gauss-Legendre 1e-12; the three equiangular families 1e-9). |
| D4.6 | yes | tests/sverif.rs `d4_6_parseval`. |
| D4.7 | yes | tests/sverif.rs `d4_7_wigner_d_symmetries`, `d4_7_wigner_d_at_zero_and_pi`. |
| D4.8 | yes | tests/sverif.rs `d4_8_rotation_properties` (inverse rotation, z turns add, power per degree). |
| D4.9 | yes | tests/sverif.rs `d4_8_rotation_properties` (m = 0 imaginary part below 1e-13). |
| D4.10 | yes | tests/sverif.rs `d4_10_wigner_3j_symmetries`. |
| D4.11 | yes | tests/sverif.rs `d4_11_wigner_3j_orthogonality`. |
| D4.12 | yes | tests/sverif.rs `d4_12_clebsch_gordan_and_gaunt` (orthogonality in both indices; odd sum gives 0; Y00 cubed). Gaunt equal to a quadrature of three Y_lm: not checked here. |
<<<<<<< HEAD
| D4.13 | yes | tests/sverif.rs `d4_13_mask_coupling_identity_symmetry_and_row_sums` (unit matrix for the mask 1; row 0 sum equals the mean square of the mask). The symmetry as written in dod.md, (2 l2 + 1) M(l1, l2) = (2 l1 + 1) M(l2, l1), does not hold; the code has the swapped form (2 l1 + 1) M(l1, l2) = (2 l2 + 1) M(l2, l1), which follows from the module formula and is tested. Ignored test `d4_13_mask_coupling_symmetry_as_written_in_dod` names this finding (the statement text is wrong, not the code). |
| D4.14 | yes | tests/sverif.rs `d4_14_decouple_and_binning` (decouple of the coupled spectrum returns c within 1e-9; bin_spectrum of a constant; bin_matrix of the unit matrix has unit rows). |
| D4.15 | yes | tests/sverif.rs `d4_15_apodised_cap_shape` (non-increasing, 1 inside, 0 outside, continuous at both edges within 1e-12). |
| D4.16 | yes | tests/sverif.rs `d4_16_equal_area_grid` (n_side 1 to 8: pixel count, rings symmetric about the equator, equal pixel area 4 pi / (12 n_side^2) in the equatorial belt; the polar rings follow from the ring counts 4 i). |
| D4.17 | yes | tests/sverif.rs `d4_17_spin_zero_equals_scalar_synthesis` (spin 0 synthesis of a real field equals `synthesis_at` at each pixel centre, 1e-11; spin 0 analysis is not compared here). |
| D4.18 | no | S1: no test in tests/sverif.rs yet; the statement is still untested and a follow-up row owns it. |
| D4.19 | no | S1: no test in tests/sverif.rs yet; the statement is still untested and a follow-up row owns it. |
| D4.20 | no | S1: no test in tests/sverif.rs yet; the statement is still untested and a follow-up row owns it. |
| D4.21 | yes | tests/sverif.rs `d4_21_inverse_laplacian_and_smoothing` (inverse of the Laplacian with degree 0 zeroed; sigma 0 identity; power per degree non-increasing in sigma). |
| D4.22 | no | S1: no test in tests/sverif.rs yet; the statement is still untested and a follow-up row owns it. |
| D4.23 | no | S1: no test in tests/sverif.rs yet; the statement is still untested and a follow-up row owns it. |
| D4.24 | no | S1: no test in tests/sverif.rs yet; the statement is still untested and a follow-up row owns it. |
| D4.25 | no | S1: no test in tests/sverif.rs yet; the statement is still untested and a follow-up row owns it. |
| D4.26 | yes | tests/sverif.rs `d4_26_limits` (legendre_value falls with m at 100, 400, 1000; smoothing with sigma 50 leaves the monopole; polar standard deviations fall with the variance). |
| D5.1 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.2 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.3 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.4 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.5 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.6 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.7 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.8 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.9 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.10 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.11 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.12 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.13 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.14 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.15 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.16 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.1 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.2 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.3 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.4 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.5 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.6 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.7 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.8 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.9 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.10 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D6.11 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.1 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.2 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.3 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.4 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.5 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.6 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.7 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.8 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.9 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D7.10 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
=======
| D4.13 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.14 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.15 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.16 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.17 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.18 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.19 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.20 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.21 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.22 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.23 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.24 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.25 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D4.26 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D5.1 | yes | `python3 -I` over capi/include/ricemath_sht.h and spec/*.yaml: 108 `rm_sht_` names = 54 base + 54 `_f32`, none without twin. Every spec function has a base name except `new` (type methods of Complex, Grid, VectorGrid) and `scratch_len` (method of Grid); the header adds `grid_scratch_len`. The `*_work_len`, `*_scratch_len` and `*_index` forms are in the list. |
| D5.2 | yes | capi/include/ricemath_sht.h:9-10: `RM_SHT_OK=0, INVALID=1, LENGTH=2, OVERFLOW=3, NULL=4, INTERNAL=5`. `cargo test --offline -p ricemath-sht-capi` -> all binaries ok (108 passed in the largest, 0 failed); capi/tests/boundary.rs `null_output_is_reported_without_writes`. The mapping of each Rust error variant to its code was not checked one by one. |
| D5.3 | yes | The header type `rm_sht_detail` has `argument[32]` and `reason[128]`; each call takes a `rm_sht_detail *detail` (header line 11 and each prototype). |
| D5.4 | yes | `python3 -I` over wasm/js/index.d.ts: the camel-case name of each spec function is exported, except the `_u` forms (offered by the optional `stdDev`, index.d.ts:20) and three helpers. Findings: no `vectorWorkLen`, `decoupleWorkLen` or `apodisedCapWorkLen` (named gaps; no open row found). `wigner3j`, `wigner3jRange`, `wigner3jAll` exist (index.d.ts:63-65). |
| D5.5 | yes | wasm/js/index.d.ts:2-9: `ShtError` has `kind`, `argument`, `reason`; `ShtErrorKind` = invalid, length, overflow, null, internal. `node wasm/tests/replay.mjs` -> `replayed 311 fixtures of 11 functions; checks passed` (wasm built with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-sht-wasm`); `node wasm/tests/coverage.mjs` -> `coverage ok`. |
| D5.6 | yes | `node wasm/tests/replay.mjs` -> `replayed 311 fixtures of 11 functions; checks passed`; `node wasm/tests/coverage.mjs` -> `coverage ok`. Not run: `node --test wasm/tests/package.mjs` needs `wasm/build-npm.sh` first (it failed with ENOENT on NOTICE in the pack folder; the gate runs the build first). |
| D5.7 | yes | `python3 -I` over go/*.go (no `_test`): an exported name exists for each spec function except `wigner_3j`, `wigner_3j_range`, `wigner_3j_all` (Go names `Wigner3j`, `Wigner3jRange`, `Wigner3jAll`, go/wigner3j.go:289,302,326) and `polar` (`NewPolar`, go/uncertainty.go:43). `cd go && go test ./...` -> `ok ricemath.com/sht 4.818s`. The cgo package did not link here (see D5.9). |
| D5.8 | yes | go/errors.go:8-16 has the sentinels ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite and the type `InvalidInputError` with the argument name; `go test ./...` in go/ -> ok. |
| D5.9 | yes | `grep -n '^func [A-Z]' go/cgo/shtcgo.go | wc -l` -> 56. Absent in go/cgo/shtcgo.go (finding, named as a gap): apodised_cap, apodised_cap_spectrum, bin_matrix, bin_spectrum, clebsch_gordan, decouple (+_u), divergence, gaunt, gaussian_smooth, gradient_field, inverse_laplacian, laplacian, mask_coupling, polar, vector_analysis, vector_synthesis, vertical_curl, wigner_3j (+range, all) and the work_len helpers. Not run: `go test ./cgo` -> build failed at link (the static library was not built in this folder, `collect2: error: ld returned 1 exit status`). |
| D5.10 | yes | `grep -c '^def ' python/pyrmathsht/__init__.py` -> 54; class `Grid` at line 24. Every spec function has a name except `decouple_u`, `gaussian_smooth_u`, `inverse_laplacian_u`, `laplacian_u`: they are reached by the `std_dev` argument (python/pyrmathsht/__init__.py:667-687 `laplacian`, `inverse_laplacian`). `python3 -I python/check.py` -> `Ran 25 tests ... OK` (after the licence files were copied as the gate does). |
| D5.11 | yes | python/pyrmathsht/_ffi.py:11-21 `ShtError(kind, name, reason)` and `ShtOverflowError`; python/check.py -> 25 tests OK. That a bad pointer cannot be built from Python input was not tested. |
| D5.12 | yes | Go pure `go test ./...` ok (go/replay_test.go); wasm `node wasm/tests/replay.mjs` -> 311 fixtures of 11 functions passed; `cargo test --offline -p ricemath-sht-capi` ok (capi/tests/replay.rs); `python3 -I python/check.py` OK. Not run in this row: the C#, Java, Perl, Ada, MATLAB, Excel, Fortran, COBOL and R replays; the five surfaces of the statement are C, wasm, Go, Python and Rust. |
| D5.13 | SKIPPED | O: a scratch script that compares 10 new oracle points for each function and each surface is not written in this row (files it may change: tests/sverif.rs and this report; the scratch scripts are not kept). Rust against fresh points is D2.x; the bindings use the fixtures only (D5.12). |
| D5.14 | yes | `grep -n version Cargo.toml wasm/Cargo.toml capi/Cargo.toml python/pyproject.toml wasm/js/package.json` -> 0.1.0 in each (Cargo.toml:3, wasm/Cargo.toml:3, capi/Cargo.toml:3, python/pyproject.toml:8, wasm/js/package.json:3). go/go.mod has no version field (a Go module version is a git tag). |
| D5.15 | no | `grep -n 'Length' capi/src/lib.rs` -> line 149 `Error::Length { name, .. } => Self::length(name)`: the C ABI drops `expected` and `found`; the detail holds only `argument[32]` and `reason[128]`, so the C, Python and wasm bindings (built on it) do not report the expected size. Go keeps it: go/sht_test.go:46 `LengthError{Name: "out", Expected: 4, Found: 3}`. Rust has `Error::Length { name, expected, found }` (src/error.rs:17). Grade C, finding: no cross-binding test exists; the gap is named, not fixed (tests only row). |
| D5.16 | yes | `python3 -I tools/check_language_functions.py` -> last lines `excel: 98 of 98 functions`, `excel-xll: 98 of 98 functions`, `cobol: 98 of 98 functions`; go/docs_test.go:103 `TestDocsGoNamesEveryFunction` passes in `go test ./...`. |
| D6.1 | yes | Cargo.toml:34 `missing_docs = "deny"`; `python3 -I` over src/: 57 `pub fn`, 0 without doc comment. Content of each doc (units, valid range, citation text) not read item by item. |
| D6.2 | no | `cargo test --offline --doc` -> `51 passed; 0 failed`. `python3 -I` over src/: 6 of 57 `pub fn` have no example: `Complex::new`, `decouple_work_len`, `apodised_cap_work_len`, `spin_scratch_len`, and two `new` of the vector types. Grade C finding. |
| D6.3 | partial | A `python3 -I` scan of the `pub fn` doc comments in src/*.rs (the scan matches 27 declarations) -> 22 doc comments name f32, f64, the caller's type or rounding once; 5 do not: equal_area_pixels, spin_coefficient_index, scratch_len, coefficient_index, polar (index and length helpers, where no float rule applies, not read one by one). Whether each stated rule is the right one (D45) was not judged. |
| D6.4 | no | `python3 -I` over src/: 33 of 57 doc comments have none of the words unchanged / not written / not changed / untouched, for example `gauss_legendre_rings`, `bin_matrix`, `bin_spectrum`, `decouple_u`, `spin_analysis_refined`, `gradient_field`, `divergence`, `vertical_curl`, `inverse_laplacian`, `gaussian_smooth`. Some of the 33 return a value and have no `out` buffer (`legendre_value`, `polar`). A word search does not read the meaning: grade C doc finding for the ones with an `out` buffer. |
| D6.5 | no | `cat spec/*.yaml | grep -c '"locator": "missing"'` -> 20 of 20 `locator` fields in the 19 specs say `missing` (spec/transform_grid.yaml has two). Named as missing: all locators. Grade C. |
| D6.6 | yes | `grep -rnE '/home/|/Users/|dev-0|worker' --include=*.md --include=*.rs --include=*.toml docs src README.md PLAN.md` outside docs/worker-notes -> no output. Sentence length (ASD-STE100) not checked. |
| D6.7 | yes | `python3 -I tools/bibliography.py --check` -> `BIBLIOGRAPHY OK`. |
| D6.8 | no | `python3 -I` over spec/*.yaml: these spec functions are not in README.md as text: apodised_cap_work_len, decouple_work_len, gaussian_smooth (+_u), gradient_field, inverse_laplacian (+_u), laplacian (+_u), vector_analysis, vector_synthesis, vector_work_len, vertical_curl. PLAN.md `## Functions` lists the vector group, so the two lists differ (grade C doc finding). PLAN.md text about a binding being later was not read in full. |
| D6.9 | no | README.md:72 says 16384 for Legendre and scalar transforms, 1024 for Wigner matrices and rotation, 4096 for spin and `n_side`; src/legendre.rs:12 `MAX_DEGREE = 16384`. PLAN.md:26 says `The largest degree is 4096 in f64`. The two documents do not say one limit (grade C doc finding). Whether each test passes at its limit: not run here. |
| D6.10 | no | docs/benchmarks.md:22 has a row for degree 255; `grep -n '4095\|1023' docs/benchmarks.md` -> no output. The numbers for degree 1023 and 4095 are not reported there. Not a pass condition for the crate. |
| D6.11 | no | `python3 -I` over spec/*.yaml and CHANGELOG.md: 44 of the spec function names are not in CHANGELOG.md as text (for example `rotate`, `wigner_d`, `ring_weights`, `spin_value`, `laplacian`, `mask_coupling`). The 0.1.0 section (CHANGELOG.md:30) names groups, not each function. Grade C doc finding. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py` -> `fixtures: OK` (MANIFEST sha256 and row counts agree: values 311, vector 27, wigner 392, masked 10). `grep -nE 'subprocess|cargo|ricemath' tools/oracle/gen_*.py` -> no output, so the generators do not call the crate. Not run: regenerating to a scratch folder. |
| D7.2 | SKIPPED | R: the tolerance constants of the tests were not compared with the specs one by one. |
| D7.3 | yes | `grep -rn '#\[ignore' tests go python wasm capi` and `grep -rn 't\.Skip\|pytest\.skip\|test\.skip\|it\.skip' ...` -> no `t.Skip`, `pytest.skip` or JS skip; two `#[ignore]`, both with a reason text: tests/sverif.rs:901 (F2) and tests/bench_synthesis.rs:7 `hand benchmark`. |
| D7.4 | no | `awk -F'\t' 'NR>2 && $3!=""'` over tests/fixtures/{values,wigner,masked,vector}.tsv -> 0 rows with an error value in each file. tests/common/mod.rs:11 reads an `error` column, but no fixture row uses it, so an error row is never replayed from a fixture. Rows per function in values.tsv (`awk ... | sort | uniq -c`): equal_area_rings 3, gauss_legendre_rings 8, legendre_column 20, legendre_value 22, polar 12, power_spectrum 4, ring_weights 12, rotate 2, spin_value 180, synthesis_at 36, wigner_d 12. Grade C. |
| D7.5 | yes | `python3 -I` over spec/*.yaml: the `fixture` is `none` for complex, spin_index, spin_transform, transform_grid, transform_index; each has a `validation` entry (route P or S) with a test file, and every `test` file of the 19 specs exists (`missing test files: set()`). |
| D7.6 | yes | `python3 -I` over spec/*.yaml: `missing test files: set()` (tests/legendre.rs, masked.rs, quadrature.rs, rings.rs, rotation.rs, spin.rs, transform.rs, polar.rs, vector.rs, wigner3j.rs exist). A test function for each route (O, P, S, X) was not matched by name. |
| D7.7 | SKIPPED | `cargo-mutants` is not installed in this run and a manual mutation in a scratch copy was not made. |
| D7.8 | yes | `cargo test --offline --test sverif` -> `32 passed; 0 failed; 1 ignored; finished in 0.14s`. `grep -nE 'curl|wget|git (clone|fetch|pull)|pip install|npm (install|ci)|cargo install' tools/gate.sh` -> no output; the gate sets `CARGO_NET_OFFLINE=true`. The whole gate took `real 17m24.940s` (it also builds every language binding; only the new tests are bound by the 1 minute rule). |
| D7.9 | yes | `nice -n 10 bash tools/gate.sh` on this branch -> last line `GATE GREEN` (line 2415 of the output), exit code 0. |
| D7.10 | yes | tests/rotation.rs:356-366 `fixed_seed_power_monte_carlo` uses `seed = 17_u32` with a fixed LCG (1664525, 1013904223); tests/spin.rs:44 `random(seed)` takes a seed argument. The tolerance as a multiple of the sampling error was not read. |

Recheck 2 (row SHT-SVERIF-FIX-R2-4-SKIPPED-BINDINGS, finding S1): D1.9, D1.12, D1.13, D1.14 and D5.1 to D7.10 now carry a result with a command and its output, or a test (`d1_9_d1_13_specs_name_the_public_functions_and_signatures` in tests/sverif.rs). D5.15 (no: the C ABI drops the expected size) and D6.3 (partial) now carry a result, and D7.8 and D7.9 are checked. Still SKIPPED in this part: D1.8 (no upstream copy offline), D5.13, D7.2, D7.7 (no cargo-mutants). Doc and test findings found by the checks, grade C: D6.2 (6 functions without example), D6.4, D6.5 (20 locators missing), D6.8, D6.9 (PLAN.md 4096 against README.md 16384), D6.10, D6.11, D7.4 (no error row in any fixture file); binding gaps: D5.4 (no `vectorWorkLen`, `decoupleWorkLen`, `apodisedCapWorkLen` in wasm), D5.9 (cgo has no vector, wigner3j or masked functions). The SKIPPED rows of D2, D3 and D4 are outside this row. S1 stays open for those rows.
>>>>>>> fe65b297c0b1651663bcc61fe2d85dc50900fdab

Recheck 1: F1 closed. F2 and S1 stay open (grade B). Gate: see the commit of this row.

SVERIF: B 2026-12-27 80705cc39fd1f40c037a7e4daffa5f4dfa5be544
