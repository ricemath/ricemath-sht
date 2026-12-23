Read the plan and the source rules first.
Inspect the C interface and the gate to build the Python package over the existing library.
Start with package tests, then add wrappers and offline wheel support.
Run the Python checks and the project gate. Keep fixtures unchanged.
- 2026-12-23T03:44:13Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-4f11ccd69dfe4e3fa68ef84ced7ac038.md, python/tests/test_package.py.
The first tests failed because the package did not exist. Added the C bridge and all Rust-named functions, including required-uncertainty aliases. Next: fixture and bit checks, wheel tests and the gate.
Coverage and structured-error checks pass. Added all-fixture replay on four threads, direct C bit checks for six uncertainty paths, invalid deviations and a direct kernel-sum check.
