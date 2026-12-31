Read the task and repository rules. The requested follow-up is the COBOL shim generator complexity finding.
Extract argument-field conversion from build while keeping generated C and entry names unchanged.
Run focused generator, complexity, and number-form tests through mw-test. Leave the full gate to merge tests.
The existing shim output check passed. Extracted field_parts from build; the output check still passes without regenerating files. The complexipy package is not installed; focused C form tests are running.
C generators, lint policy, Ruff for C generators, cargo fmt, and diff whitespace checks pass. Direct Rust selections through mw-test collected no tests or rejected arguments; using the existing focused Node test entry points instead.
Finished: mw-test tools/tests/capi_number_forms.mjs tools/tests/capi_number_coverage.mjs passed both Node tests and 110 Rust tests, including fixture replay. Coverage reports 128 functions across 13 languages. Cargo fmt, workspace Clippy with -D warnings, Ruff, lint policy, and shim output checks pass. Full gate is reserved for merge tests; complexipy is unavailable locally.
