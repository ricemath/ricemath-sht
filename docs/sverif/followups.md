KEY_TAIL: SVERIF-FIX-R3-1-WRITE-OVERFLOW-ERRORS
TITLE: Sht SVERIF: Overflow and Write errors, polar and f32 power (F4, F5, F6, F8)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4, F5, F6 and F8 of docs/sverif/report.md. Turn on the ignored tests d3_23_f4_write_variant_from_public_call, d3_22_polar_zero_and_overflow, d3_24_f32_large_intermediates and d3_15_f8_huge_side_overflow_variant in tests/sverif.rs. Files it may change: src/, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given polar(MAX + i MAX) with zero variance, when it runs, then it returns Overflow (tests/sverif.rs, d3_22_polar_zero_and_overflow).
2. Given power_spectrum in f32 with coefficients f32::MAX / 4, when it runs, then it returns an error or a finite value (tests/sverif.rs, d3_24_f32_large_intermediates).
3. Given equal_area_pixels(usize::MAX), when it runs, then it returns Overflow (tests/sverif.rs, d3_15_f8_huge_side_overflow_variant).
4. Given a failing format writer, when a public call writes, then it returns Error::Write (tests/sverif.rs, d3_23_f4_write_variant_from_public_call).

KEY_TAIL: SVERIF-FIX-R3-2-DECOUPLE-WIGNER-CONTRACT
TITLE: Sht SVERIF: decouple_u broadcast deviation and wigner_3j_all contract (F3, F9)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F3 and F9 of docs/sverif/report.md. Turn on the ignored tests d3_12_f3_decouple_broadcast_deviation and d2_13_f9_family_returns_count in tests/sverif.rs, or change the statements D3.12 and D2.13 of docs/sverif/dod.md to the documented behaviour. Files it may change: src/, docs/sverif/dod.md, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a one-value std_dev for a two-value system, when decouple_u runs, then the result matches the statement D3.12 (tests/sverif.rs, d3_12_f3_decouple_broadcast_deviation).
2. Given wigner_3j_all(9, 7, 3, -2), when it runs, then the result matches the statement D2.13 (tests/sverif.rs, d2_13_f9_family_returns_count).

KEY_TAIL: SVERIF-FIX-R3-3-DOD-D4-13-AND-DOCS
TITLE: Sht SVERIF: fix dod.md D4.13 text and the doc findings (S1, S2)
SIZE: m
DEPENDS_ON: none
TEXT: Findings S1 (ignored test d4_13_mask_coupling_symmetry_as_written_in_dod) and S2 of docs/sverif/report.md. The code is right and the statement text of D4.13 has l1 and l2 swapped. Fix the statement, then fix the doc findings D6.2, D6.4, D6.5, D6.8, D6.9, D6.10, D6.11 and D7.4. Files it may change: docs/sverif/dod.md, docs/, tests/sverif.rs. Limits: tests and documents only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the corrected D4.13 text, when the test runs, then it passes without ignore (tests/sverif.rs, d4_13_mask_coupling_symmetry_as_written_in_dod).
2. Given the report table, when D6.2 and D6.4 to D6.11 are read, then each is yes with evidence (docs/sverif/report.md).

KEY_TAIL: SVERIF-FIX-R3-4-BINDING-GAPS
TITLE: Sht SVERIF: wasm work-length functions and cgo coverage (S3)
SIZE: m
DEPENDS_ON: none
TEXT: Finding S3 of docs/sverif/report.md (D5.4 and D5.9). Add the missing wasm functions vectorWorkLen, decoupleWorkLen and apodisedCapWorkLen, and the cgo vector, wigner3j and masked functions, or change the statements. Files it may change: wasm/, go/, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the wasm package, when its exports are listed, then the three work-length functions exist (docs/sverif/report.md, D5.4).
2. Given the cgo package, when its functions are listed, then vector, wigner3j and masked functions exist (docs/sverif/report.md, D5.9).
