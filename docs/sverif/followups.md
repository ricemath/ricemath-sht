KEY_TAIL: SVERIF-FIX-R2-1-MASK-COUPLING-FINITE
TITLE: Sht mask_coupling: finite result or error for f64::MAX (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md: mask_coupling(&[1.0, f64::MAX, 0.5], 2) returns Ok with a non-finite value. Turn on the ignored test f2_mask_coupling_with_the_largest_value_is_finite_or_an_error in tests/sverif.rs. Files it may change: src/masked.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the mask [1.0, f64::MAX, 0.5] and lmax 2, when mask_coupling runs, then it returns an error or only finite values (tests/sverif.rs, f2_mask_coupling_with_the_largest_value_is_finite_or_an_error).
2. Given the other calls of D3.1, when extreme values run, then each still gives a finite result or an error (tests/sverif.rs, extreme_float_arguments_give_a_finite_result_or_an_error).

KEY_TAIL: SVERIF-FIX-R2-2-SKIPPED-D2-D3
TITLE: Sht SVERIF: tests for the SKIPPED statements D2.7 to D2.22 and D3.9 to D3.28 (S1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding S1 of docs/sverif/report.md: these statements have no test. Add tests to tests/sverif.rs with oracle points from tools/sverif/fresh_points.py. A failing statement gets an ignored test that names its finding. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh oracle points for D2.7 to D2.19, when the tests run, then each agrees within the route tolerance (tests/sverif.rs).
2. Given the statements D3.9 to D3.28, when the tests run, then each error or edge case holds, or an ignored test names its finding (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R2-3-SKIPPED-D4
TITLE: Sht SVERIF: tests for the SKIPPED statements D4.13 to D4.26 (S1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding S1 of docs/sverif/report.md: these property statements have no test. Add tests to tests/sverif.rs. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the statements D4.13 to D4.26, when the tests run, then each property holds, or an ignored test names its finding (tests/sverif.rs).
2. Given the report table, when it is read, then each of these statements is yes or no with evidence (docs/sverif/report.md).

KEY_TAIL: SVERIF-FIX-R2-4-SKIPPED-BINDINGS
TITLE: Sht SVERIF: check the bindings D5.1 to D7.10 and D1.8 to D1.14 (S1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding S1 of docs/sverif/report.md: the binding statements D5, D6, D7 and the SKIPPED D1 statements were not checked. Check each with a command and its output, or a test. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the statements D5.1 to D5.16, D6.1 to D6.11 and D7.1 to D7.10, when each is checked, then the report holds a result with a command and its output (docs/sverif/report.md).
2. Given the statements D1.8, D1.9 and D1.12 to D1.14, when each is checked, then the report holds a result with evidence (docs/sverif/report.md).
