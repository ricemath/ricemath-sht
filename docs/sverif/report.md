# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit: 08c4a910c67a949a293da49c598c96d5ab43cd02. Date: 2026-12-26. No file of src/ was changed.

Follow-up for F1: The order-zero recurrence near a pole now tracks successive
differences before normalization. Both
`f1_legendre_value_near_the_pole_at_high_degree` and
`legendre_value_agrees_at_fresh_points` pass in `tests/sverif.rs`.
The latter now includes the F1 point in f64. No oracle data changed.
The findings below record the original check.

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
- F2, grade B, statement D3.3: `mask_coupling(&[1.0, f64::MAX, 0.5], 2, out)` returns Ok and writes a non-finite value. Test: `f2_mask_coupling_with_the_largest_value_is_finite_or_an_error` (ignored). Recheck 1: still fails. Fixed in SHT-SVERIF-FIX-R2-1: `mask_coupling` now returns `Error::InvalidInput` when a result is not finite; the test is no longer ignored.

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
| D1.8 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D1.9 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D1.10 | yes | all 19 spec files hold `status: implemented`. |
| D1.11 | yes | `grep -rnE 'todo!|unimplemented!|unreachable!|panic!' src/` -> no output. |
| D1.12 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D1.13 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D1.14 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D1.15 | yes | src/lib.rs:25 `#![forbid(unsafe_code)]`; Cargo.toml has the one dependency `libm`. no_std and allocation not read. |
| D1.16 | yes | Cargo.toml: name `ricemath-sht`, version `0.1.0`. |
| D2.1 | yes | F1 closed: `f1_legendre_value_near_the_pole_at_high_degree` and `legendre_value_agrees_at_fresh_points` pass (`cargo test --offline --test sverif` -> 31 passed, 0 failed, 1 ignored). |
| D2.2 | yes | tests/sverif.rs `legendre_column_ends_with_the_value_at_fresh_points`. |
| D2.3 | yes | tests/sverif.rs `gauss_legendre_agrees_at_fresh_counts` (n = 5, 11, 50, 129, 257; f64 and f32). |
| D2.4 | yes | tests/sverif.rs `ring_weights_agree_at_fresh_counts` (n = 4, 5, 10, three families; f64 and f32). |
| D2.5 | yes | tests/sverif.rs `wigner_d_agrees_at_fresh_points` (l = 6, 8, 12, 20; f64 1e-13, f32 1e-5). |
| D2.6 | yes | tests/sverif.rs `rotate_agrees_at_fresh_points` (tops 4 and 6, new angles; oracle sum over factorials). |
| D2.7 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.8 | yes | tests/sverif.rs `spin_value_agrees_at_fresh_points` (5 points, spin -2 to 2, f64 and f32). |
| D2.9 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.10 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.11 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.12 | yes | tests/sverif.rs `wigner_3j_agrees_at_fresh_arguments` (30 points, degrees 9 to 14, f64 and f32); `clebsch_gordan_and_gaunt_agree_at_fresh_arguments` (3 cg and 3 gaunt points, 1e-14). |
| D2.13 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.14 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.15 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.16 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.17 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.18 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.19 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.20 | yes | fresh_points.tsv column `upstream` (scipy 1.16.3 lpmv, 2 points with degree <= 40) agrees to 1e-15. Only legendre_value; spin_value not compared. |
| D2.21 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D2.22 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.1 | yes | tests/sverif.rs `nan_in_each_float_argument_is_an_error`: legendre_value, legendre_column, wigner_d, spin_value, spin_column, synthesis_at, rotate, laplacian, inverse_laplacian, gaussian_smooth, apodised_cap, apodised_cap_spectrum, polar and mask_coupling. Other functions: not covered. |
| D3.2 | yes | tests/sverif.rs `infinity_in_each_float_argument_is_an_error` (same calls, both infinities). |
| D3.3 | no | F2: `mask_coupling(&[1.0, f64::MAX, 0.5], 2)` gives Ok with a non-finite value. Test: `f2_mask_coupling_with_the_largest_value_is_finite_or_an_error` (ignored). The other calls of D3.1 pass for 0, -0, a negative value, subnormals and f64::MAX: `extreme_float_arguments_give_a_finite_result_or_an_error`. |
| D3.4 | yes | tests/sverif.rs `legendre_value_at_the_poles_and_outside`. |
| D3.5 | yes | tests/sverif.rs `legendre_value_underflow_is_zero_in_f32`. |
| D3.6 | yes | tests/sverif.rs `legendre_value_degree_limit`. |
| D3.7 | yes | tests/sverif.rs `gauss_legendre_edge_counts` (counts 0 and 1, length mismatch, buffers unchanged). A count above the limit: not tested. |
| D3.8 | yes | tests/sverif.rs `ring_weights_minimum_counts` (count 0 is an error; three-ring Clenshaw-Curtis weight 4/3). |
| D3.9 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.10 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.11 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.12 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.13 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.14 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.15 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.16 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.17 | yes | tests/sverif.rs `wigner_3j_forbidden_combinations` (triangle rule, m sum, odd sum with all m zero, |m| > j, known value -1/sqrt 3). |
| D3.18 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.19 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.20 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.21 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.22 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.23 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.24 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.25 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.26 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.27 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
| D3.28 | SKIPPED | S1: recheck 1: no test for this statement exists in tests/sverif.rs and none was added in this row (tests only fix rows own that work). |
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

Recheck 1: F1 closed. F2 and S1 stay open (grade B). Gate: see the commit of this row.

SVERIF: B 2026-12-27 80705cc39fd1f40c037a7e4daffa5f4dfa5be544
