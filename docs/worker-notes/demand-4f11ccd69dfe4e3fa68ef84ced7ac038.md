Read the plan and the source rules first.
Inspect the C interface and the gate to build the Python package over the existing library.
Start with package tests, then add wrappers and offline wheel support.
Run the Python checks and the project gate. Keep fixtures unchanged.
- 2026-12-23T03:44:13Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-4f11ccd69dfe4e3fa68ef84ced7ac038.md, python/tests/test_package.py.
The first tests failed because the package did not exist. Added the C bridge and all Rust-named functions, including required-uncertainty aliases. Next: fixture and bit checks, wheel tests and the gate.
Coverage and structured-error checks pass. Added all-fixture replay on four threads, direct C bit checks for six uncertainty paths, invalid deviations and a direct kernel-sum check.
- 2026-12-23T03:49:46Z launcher: no commit for 61 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-4f11ccd69dfe4e3fa68ef84ced7ac038.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/build_backend.py, python/pyproject.toml, python/pyrmathsht/__init__.py, python/pyrmathsht/_ffi.py, python/pyrmathsht/libricemath_sht_capi.so, python/pyrmathsht/py.typed, python/tests/test_numeric.py, python/tests/test_package.py.
The fixture replay now uses the same Legendre tolerance as Rust. Ring fixtures hold weights only; the replay now selects that output. The wheel has both licences, type marker and native library. Next: run the full gate.
All seven Python tests pass from the extracted wheel in under one second. Ruff passes after formatting. The full project gate is running.
Added fixed-seed Monte Carlo checks for polar and power first-derivative uncertainty. Corrected the wheel licence metadata paths. All Python checks run on wheel contents.
All eight installed-wheel tests pass in about one second. The Monte Carlo check uses a scoped fixed-seed RNG lint exception, as the fixture generator does. Ruff passes.
Added a metadata test for the Cargo version, Python floor, dependency list and exact licence copies. The documented offline pip install is under test in a temporary directory.
The documented pip command built and installed the wheel offline in a temporary directory. Its example printed index 4 and the documented map sample. All nine Python tests pass; the full gate is still running.
The full gate exited 0 and ended with GATE GREEN. Run it again on the final files because the metadata test was added after the first Python gate step ran.
Final file review is complete. The package contains no third-party Python dependency, fixtures are unchanged, and no Rust source changed. Waiting for the final gate run.
- 2026-12-23T03:54:21Z launcher: no commit for 60 s; 729 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/worker-notes/demand-4f11ccd69dfe4e3fa68ef84ced7ac038.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/build_backend.py, python/check.py, python/pyproject.toml, python/pyrmathsht/__init__.py, python/pyrmathsht/_ffi.py.
Final gate exited 0 and ended with GATE GREEN. All nine Python tests and Ruff passed. Mypy was skipped because it is not installed. The offline pip install and documented output passed. Work is complete.
