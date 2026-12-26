KEY_TAIL: SVERIF-FIX-1-LEGENDRE-POLE-ACCURACY
TITLE: Sht legendre_value: fix the accuracy near x = -1 at degree 4096 (F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: legendre_value(0, 4096, -0.9999990463256836) is 4e-11 off the oracle value 1.1760112504150761. Turn on the ignored test f1_legendre_value_near_the_pole_at_high_degree in tests/sverif.rs. Files it may change: src/legendre.rs, tests/sverif.rs, tests/legendre.rs, docs/methods/. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given m=0, degree=4096 and x=-0.9999990463256836 in f64, when legendre_value runs, then the result is within 32768 eps times the scale of 1.1760112504150761 (tests/sverif.rs, f1_legendre_value_near_the_pole_at_high_degree).
2. Given every point of tests/sverif/generated/fresh_points.tsv, when legendre_value runs in f64 and f32, then each value is within the route limit (tests/sverif.rs, legendre_value_agrees_at_fresh_points).

KEY_TAIL: SVERIF-FIX-2-SKIPPED-STATEMENTS
TITLE: Sht SVERIF: check the statements of dod.md that report.md marks SKIPPED (S1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding S1 of docs/sverif/report.md: most statements of D2 to D7 and the bindings of D5 were not checked. Add tests to tests/sverif.rs for the SKIPPED statements of D2.5 to D2.19, D3.1 to D3.3 and D4.1 to D4.12, and update the table of docs/sverif/report.md. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh oracle points for wigner_d, rotate, spin_value, clebsch_gordan and gaunt, when the tests run, then each agrees within the route tolerance (tests/sverif.rs).
2. Given NaN, infinity and subnormal inputs for each float argument, when each public function runs, then it returns an error or a finite value and does not panic (tests/sverif.rs).
3. Given the statements D4.1 to D4.12, when the tests run, then each property holds, or an ignored test names its finding (tests/sverif.rs).
