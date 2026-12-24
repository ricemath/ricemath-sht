Start: investigating gate failure 'AssertionError: vector_gradient' in Python package lint/wheel tests.
Fixed python tests: skip Rust-only fixture families and vector.rs coverage; rerunning gate.
Split vector fixtures into tests/fixtures/vector.tsv (other bindings replay values.tsv only); rerunning gate.
- 2026-12-24T13:42:41Z launcher: no commit for 61 s; 218 s elapsed. Files changed so far: ada/.gitignore, ada/src/ricemath_sht-quadrature.adb, ada/src/ricemath_sht-quadrature.ads, ada/src/ricemath_sht-rings_api.adb, ada/src/ricemath_sht-rings_api.ads, ada/tests/src/rings_tests.adb, ada/tests/src/rings_tests.ads, ada/tests/src/test_main.adb, docs/worker-notes/demand-c8f6d83debc84eb8ba6d593fa0006170.md, python/tests/test_numeric.py, python/tests/test_package.py, tests/common/mod.rs.
