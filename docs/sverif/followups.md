KEY_TAIL: SVERIF-FIX-R4-1-SHT-TESTS-D4-18-25
TITLE: Sht SVERIF: tests for the untested statements D4.18 to D4.25 (S1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding S1 of docs/sverif/report.md (statements D4.18 to D4.20 and D4.22 to D4.25 have no test). No test is ignored for it; the row adds tests that run in under 5 seconds each. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the statements D4.18 to D4.20, when `cargo test --offline --test sverif` runs, then one test per statement passes (tests/sverif.rs).
2. Given the statements D4.22 to D4.25, when `cargo test --offline --test sverif` runs, then one test per statement passes (tests/sverif.rs).
3. Given docs/sverif/report.md, when D4.18 to D4.25 are read, then each is yes with the test name.

KEY_TAIL: SVERIF-FIX-R4-2-CGO-VECTOR-WIGNER-MASKED
TITLE: Sht SVERIF: cgo vector, wigner3j and masked functions (S3, D5.9)
SIZE: m
DEPENDS_ON: none
TEXT: Finding S3 of docs/sverif/report.md (D5.9): go/cgo has no vector, wigner3j or masked function. Add them, or change the statement D5.9. Files it may change: go/, docs/sverif/dod.md, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the cgo package, when its functions are listed, then vector, wigner3j and masked functions exist (docs/sverif/report.md, D5.9).
2. Given `go test ./cgo`, when it runs, then it passes.

KEY_TAIL: SVERIF-FIX-R4-3-C-ABI-LENGTH-DETAIL
TITLE: Sht SVERIF: C ABI keeps the expected size of a length error (D5.15)
SIZE: m
DEPENDS_ON: none
TEXT: Statement D5.15 of docs/sverif/report.md: the C ABI drops `expected` and `found` of Error::Length. Keep them in the error detail, or change the statement. Files it may change: capi/, python/, wasm/, docs/sverif/dod.md, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a call through the C ABI with a short `out`, when it returns, then the error detail holds the expected and found sizes (capi/tests).
2. Given the Python and wasm bindings, when they get the same call, then the error text names both sizes.

KEY_TAIL: SVERIF-FIX-R4-4-ERROR-ROWS-IN-FIXTURES
TITLE: Sht SVERIF: error rows in the fixture files (D7.4)
SIZE: m
DEPENDS_ON: none
TEXT: Statement D7.4 of docs/sverif/report.md: no fixture row has an error value. Add error rows from the generator. Files it may change: tools/oracle/, tests/fixtures/, tests/common/, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/fixtures/values.tsv, when the error column is read, then at least one row has an error value, made by tools/oracle/gen_fixtures.py.
2. Given the replay tests, when `cargo test --offline` runs, then each error row is replayed and passes.

## Open-finding repair record

This record supplements the original task rows above. It does not assign a grade.
The old report is a record of earlier runs. The current evidence follows.

- S1, D4.18: repaired. `tests/sverif_open.rs::d4_18_spin_refinement_reduces_measured_error`
  measures plain analysis and zero through four residual corrections for all five spins.
  It checks that the error falls and that the final error is below the stated bound.
- S1, D4.19: repaired. `d4_19_spin_conjugation_and_lowering` checks conjugation and
  the lowering derivative at interior angles. Its comment gives the finite-difference error rule.
- S1, D4.20: repaired. `d4_20_vector_gradient_curl_and_solid_rotation` checks both
  zero cross components and the signed curl coefficient of solid rotation.
- S1, D4.22: repaired. `d4_22_linear_uncertainty_matches_basis_sums` constructs a
  matrix from plain calls on real basis vectors. It checks real variance, imaginary
  variance and covariance for scalar synthesis, scalar analysis, rotation, the
  Laplacian and spin synthesis and analysis. This route does not use the uncertainty
  implementation to form its expected covariance.
- S1, D4.23: repaired for the sampled spin synthesis map. `d4_23_uncertainty_scaling_and_positive_semidefinite`
  checks exact scaling by two and the covariance determinant. This is not an
  exhaustive check of all uncertainty functions or arbitrary scale factors.
- S1, D4.24: repaired. `d4_24_power_uncertainty_fixed_seed_sampling_error` uses
  20,000 trials and seed 17. The bounds are six sampling standard errors. Paired
  opposite noise tests the bias without the linear noise term. The analytic bias
  also equals the weighted sum of input variances.
- S1, D4.25: repaired in part. `d4_25_repeatability_and_documented_f32_rounding`
  checks repeated result bits and sampled Legendre f32 rounding. A second platform
  cannot be tested in this repository checkout. Cross-platform equality remains
  unverified. Do not read this local test as proof for every public function.
- S1, D1.8: cannot be closed with the offline repository. The upstream API copies
  needed for the comparison are absent, as the original report states. No upstream
  API list was guessed and no source was fetched.
- S1, D5.13: cannot be closed by the present evidence. The existing fixtures and
  C replay cover shared points. They do not supply ten new independent points per
  function for each of the five surfaces. The new property checks do not claim this.
- S1, D7.2: cannot be closed by the present evidence. The original statement needs
  a complete tolerance audit across the test suites. The new tests state reasons
  for their numerical and sampling limits. That does not prove the older limits.
- S1, D7.7: cannot be closed by the present evidence. No ten-function mutation run
  was done. A focused regression run with the old C length-error text fails as
  expected. This proves that regression only, not the ten-function statement.
- S2 / S4, D7.4: repaired. `tools/oracle/gen_fixtures.py --errors-only` makes
  `tests/fixtures/errors.tsv` from the argument rules in the specs. It updates the
  manifest through the generator. `d7_4_generated_error_rows_are_replayed_in_both_precisions`
  checks all six rows in f32 and f64 by error variant and argument name. Successful
  numeric fixtures keep their existing format and values. The new error table is
  replayed by Rust; binding coverage still has the limits named under D5.13.
- S3, D5.9: repaired as a scope statement in the prior row. `go/cgo/doc.go` and
  dod.md list the actual cgo subset and direct users to pure Go for vector,
  Wigner-symbol and masked operations. This task adds no cgo exports. Complete
  cgo parity remains outside that documented subset.
- D5.15: repaired for C error detail, Python and wasm. The C `Fault::length`
  keeps both sizes in `reason` as `length FOUND, expected EXPECTED`. The ABI
  record layout stays fixed. `capi/tests/boundary.rs::length_detail_keeps_expected_and_found`,
  `python/tests/test_limits.py::LimitTests.test_length_detail_keeps_expected_and_found`
  and `wasm/tests/replay.mjs` check the text. The C regression fails with the old
  text and passes with the repair. The cgo mapper now parses both sizes into
  `LengthError`. `go/cgo/length_detail_test.go::TestLengthDetail` checks them and
  rejects an old record instead of inventing zero sizes.
- Coverage command marked SKIPPED in the report: not run. Coverage belongs to
  merge checks in this run. A coverage percentage is not correctness evidence.
- The sole ignored SVERIF test is the documented maximum-degree rotation test.
  Its reason requires a release build. It is not an ignored numerical failure.
  The focused normal SVERIF suite has 78 passing tests and this one resource skip.
  No passing numerical regression remains ignored.
- Full gate: not run. This run forbids whole-gate commands. Merge checks must run
  `tools/gate.sh` and check exit zero and the final line `GATE GREEN`.
- D6.3: repaired as an applicability note. The five names in the original
  partial result are integer index or size functions, not real-valued algorithms.
  They have no f32 rounding rule. The generic real functions retain the rule of
  their caller type or their documented f64 computation. No float rule is added
  to an integer return value.

Validation details for this run:

- `mw-test --full tests/sverif_open.rs`: 8 passed in 0.10 seconds.
- `mw-test --full capi/tests/boundary.rs capi/tests/replay.rs -p ricemath-sht-capi`:
  5 boundary tests and 2 replay tests passed. The earlier f32 case run also passed
  all 28 comparisons.
- `mw-test --full wasm/tests/replay.mjs`: passed; 311 numeric rows and length detail.
- Python `LimitTests`: 8 passed in 0.120 seconds against the release C library.
  The test used the Python bridge with its library loader set to that built library.
  The wheel check stopped before tests because `python/LICENSE-MIT` is absent.
  This is a packaging prerequisite, not a result of the native error regression.
- `python3 -I tools/check_fixtures.py`: `fixtures: OK`.
- `python3 -I tools/bibliography.py --check`: `BIBLIOGRAPHY OK`.
- `python3 -I tools/gen_capi.py --check`: `C header matches exports`.
- Focused Clippy checks for `sverif_open` and C `boundary` passed with warnings denied.
- `mw-test --full --release tests/sverif.rs::d3_28_rotation_at_documented_degree_limit`:
  1 passed, no ignored test, in 9.96 seconds. The existing conditional ignore
  already applies only to debug builds, so no attribute change was needed.
- `go test ./cgo`: passed after the length-detail repair. The focused
  `go test ./cgo -run TestLengthDetail -count=1` also passed.
- Ruff with `tools/lint/ruff-baseline.toml` passed for the changed Python files.
  No lint exception was added. Rust formatting and diff whitespace checks passed.

### Retained review: Perl length reasons

- D5.15, Perl quadrature, rotation and rings: repaired. The C reason now has
  `length FOUND, expected EXPECTED`. The Perl bridge already preserves it.
  The three old assertions expected `wrong buffer length`. They must check
  both sizes. `perl/t/02-part2.t` checks quadrature and rotation;
  `perl/t/03-part3.t` checks rings. Each case runs in f64 and f32.
  These assertions reject the old C reason. No numeric fixture changes.
- Run the affected checks with the gate's Perl module path and the built C
  library: `prove -Iperl/lib perl/t/02-part2.t perl/t/03-part3.t`.
  The full gate remains a merge check. No local gate result is claimed here.

Retained-review validation:

- Before the repair, the two Perl files failed exactly three reason assertions:
  quadrature expected size 2, rotation expected size 25 and rings expected size 4.
  Each call supplied one value to the short buffer.
- After the repair, `prove -Iperl/lib perl/t/02-part2.t perl/t/03-part3.t`
  passed all 394 checks in one second against the release C library. This includes
  the three added f32 error cases. Use `PERL5LIB` as set in `tools/gate.sh`.
- `mw-test --full tests/sverif_open.rs capi/tests/boundary.rs -p ricemath-sht-capi -p ricemath-sht`
  passed 8 property and error-row tests and 5 C boundary tests.
- `mw-test --full tests/sverif.rs` passed 78 tests. The maximum-degree rotation
  test has its existing debug-only skip and is checked separately in release mode.
- `mw-test --full --release tests/sverif.rs::d3_28_rotation_at_documented_degree_limit`
  passed one test with no ignore in 8.36 seconds.
- Perlcritic and perltidy passed for both changed Perl files.
- Fixture integrity, bibliography and C header checks passed. No fixture was edited.

Acceptance proof map:

1. Given an open finding, when this repair record is read, then the entries above
   give its named check or state the limit of the available proof.
2. Given the repaired Perl length assertions, when the two named Perl files run,
   then all 394 checks pass. Before the repair, the same command failed the three
   exact assertions named above. The f32 cases also require both buffer sizes.
3. Given the head, when the merge checks run `tools/gate.sh`, then they must check
   exit zero and the final line `GATE GREEN`. This run did not execute the gate.
   The focused results above do not substitute for that remaining merge check.

### Retained review: MATLAB length reasons and C number forms

- D5.15, MATLAB: repaired. `matlab/tests/test_errors.m` had two assertions for
  the old C reason. Both now require `length 0, expected 1` for an empty output.
  The exception form also requires the argument name. The status form checks
  the complete message and the reason. Both forms run with double and single
  inputs. No fixture value changed.
- Before this repair, the focused Octave `test('test_errors', 'verbose')`
  run passed 7 of 9 blocks. The two length blocks failed with the new C reason.
  After this repair, `test('test_errors', 'quiet')` passes all 9 blocks.
  These checks reject the old C text in each precision.
- The path warnings quoted in the review do not prove a package test failure.
  The focused `test('test_pkg', 'quiet')` run passes its one block with those
  warnings. They occur when Octave installs an archive from a temporary folder.
  No package failure is inferred from a warning.
- C number forms: repaired. The ratio input error now converts its reason into
  the `Cow` type used by `Fault`. Before this repair, the focused C boundary
  command failed to compile at that initializer. After it, the same command
  passes all 5 boundary tests and all 8 SVERIF property tests:
  `mw-test --full tests/sverif_open.rs capi/tests/boundary.rs -p ricemath-sht-capi -p ricemath-sht`.
  `cargo build --offline --locked --release -p ricemath-sht-capi` also passes.
- `mw-test --full matlab/tests/test_pkg.m` collects no tests and fails. It does
  not run Octave blocks. The MATLAB results above use Octave directly with the
  MEX gateway built by the same command as the gate. A zero-test run is not proof.
- `mh_style`, `mh_lint` and `mh_metric --ci` pass for
  `matlab/tests/test_errors.m`. No lint exception was added.
- Acceptance criteria 1 and 2: this record names the retained findings, the
  failing checks and their passing results. The earlier open-finding record
  retains each limit of the available proof.
- Acceptance criterion 3: the full gate remains a merge check. This run does
  not claim `GATE GREEN`. Merge tests must run `tools/gate.sh`, require exit
  zero and require its last line to be `GATE GREEN`.

Focused validation after the MATLAB repair:

- Octave `test(name, 'quiet')` passed each named file: `test_docs` 3/3,
  `test_errors` 9/9, `test_new_functions` 9/9, `test_part1` 9/9,
  `test_pkg` 1/1, `test_replay` 4/4 and `test_shapes` 17/17.
  The replay reports `replayed 311 lines, 0 differences`.
  The command uses the gate's four MATLAB path entries and
  `RICEMATH_SHT_RESULTS=target/matlab/fixture_results.tsv`.
  The results file comes from the existing wasm `fixture_results` example.
- `mw-test --full capi/tests/number_forms.rs capi/tests/number_form_examples.rs capi/tests/f32_cases.rs capi/tests/f64_cases.rs capi/tests/extra.rs capi/tests/replay.rs -p ricemath-sht-capi`
  exits zero. This includes the invalid-ratio tests and both replay precisions.
- `mw-test --full tests/sverif.rs`: 78 passed and one debug-only resource skip.
- With the gate's Perl module path and built release C library,
  `prove -Iperl/lib perl/t/02-part2.t perl/t/03-part3.t` passes 394 checks.
- Fixture integrity, bibliography and generated C header checks pass.
- `mw-test --full --release tests/sverif.rs::d3_28_rotation_at_documented_degree_limit`:
  one passed, none ignored, in 7.76 seconds.
- `cargo fmt --all -- --check` and
  `cargo clippy --offline --locked -p ricemath-sht-capi --lib -- -D warnings`
  pass. The complete gate result remains pending in merge tests.

### Retained review: Kotlin length reason

- D5.15, Kotlin: repaired. `TestMainKt errors` previously failed at the
  Double synthesis reason assertion. It expected the old C text. The C bridge
  correctly returned `length 1, expected 3`. Two input scalars form one complex
  coefficient. Degree one needs three complex coefficients.
- `kotlin/src/test/kotlin/TestMain.kt::errors` now checks both sizes for Double
  and Float synthesis. Each case also checks the error kind and argument name.
  Both assertions reject the old C reason. The Kotlin error example now gives
  the current text. No wrapper code or fixture value changed.
- The review's `no replay data` lines are coverage notices from the existing
  replay. They are not the failing assertion. The limits of fixture and
  cross-binding coverage remain recorded under D5.13 above.
- `mw-test --full kotlin/src/test/kotlin/TestMain.kt` collects zero tests.
  It is not passing evidence. Run this main-based test with `kotlinc -Werror
  -jvm-target 22` and `java --enable-native-access=ALL-UNNAMED`, as in
  `kotlin/gate.sh`. Run `TestMainKt errors` with the built release C library,
  the Java and Kotlin class folders, and the Kotlin standard library.
- Acceptance criterion 1: this section records the retained finding and its
  check. The earlier record retains the proof or reason for each open finding.
- Acceptance criterion 3: merge tests must run `tools/gate.sh`, require exit
  zero and require its last line to be `GATE GREEN`. The local focused checks
  do not prove this criterion. This run does not execute a whole gate.

Kotlin retained-review validation:

- Before the repair, `TestMainKt errors` exited 1 with
  `AssertionError: error reason: length 1, expected 3` at the Double assertion.
- After the repair, compilation with `kotlinc -Werror -jvm-target 22` passed.
  `TestMainKt errors` exited zero with `errors ok`. This checks both Double
  and Float calls. Without the assertion repair, the reproduced failure above
  remains. With the old C reason, both new assertions fail.
- `TestMainKt coverage` passed: `108 wrapped, 20 with a reason`.
  `TestMainKt replay` passed: `311 rows in Double, 58 rows also in Float`.
  `TestMainKt page` passed: `74 lines in the table`.
  `python3 -I tools/gen_kotlin.py --check` exited zero.
- `mw-test --full tests/sverif_open.rs capi/tests/boundary.rs
  -p ricemath-sht-capi -p ricemath-sht` passed all 8 open-finding tests and
  5 C boundary tests. The test bodies took 0.13 seconds and 0.00 seconds.
- `mw-test --full tests/sverif.rs` passed 78 tests in 4.84 seconds, with
  the existing debug-only maximum-degree rotation skip.
- Bibliography, fixture integrity and generated C header checks passed.
  No lint exception, generated file edit or tolerance change was needed.
- Acceptance criterion 2: the reproduced failure and the passing Double and
  Float error checks above prove the retained assertion repair.
- `mw-test --full --release
  tests/sverif.rs::d3_28_rotation_at_documented_degree_limit` passed one test
  with none ignored in 7.47 seconds. The debug-only skip needs no change.
