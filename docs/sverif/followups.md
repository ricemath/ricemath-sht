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
