I will check the existing C API against the task criteria.
I will read the plan and source rules before code changes.
I will add focused tests for gaps, then fix the C boundary as needed.
I will run the project gate and record its result.
The base has no C wrapper. The first boundary test failed with no manifest; it now passes with the new workspace member and exports.
The exports use argument structs so pointer and length pairs remain explicit without long function argument lists.
Next I will check lint errors, generate the header, and add bitwise replay tests.
All 28 public operations now have f64 and f32 exports. The first workspace Clippy check passes without lint exceptions.
The header generator reads the export argument structs. Next I will test every export and replay each fixture family.
The 56 direct export comparisons pass, including all uncertainty paths with zero, positive, negative, NaN, and infinite deviations.
Fixture replay tests are in place. I am fixing test formatting and lint errors before the full gate.
- 2026-12-23T03:14:57Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/include/ricemath_sht.h, capi/src/f32_api.rs, capi/src/f64_api.rs, capi/src/lib.rs, capi/tests/boundary.rs, capi/tests/example.c, capi/tests/f32_cases.rs, capi/tests/f64_cases.rs.
- 2026-12-23T03:15:57Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/include/ricemath_sht.h, capi/src/f32_api.rs, capi/src/f64_api.rs, capi/src/lib.rs, capi/tests/boundary.rs, capi/tests/example.c, capi/tests/f32_cases.rs, capi/tests/f64_cases.rs.
All fixture families pass in both precisions. A detail overlap test exposed a write into output storage; the boundary now rejects it without writing.
The first gate stopped at the Python lint baseline check. I will fix the generator diagnostics without changing that baseline.
C lint, the C99 smoke test, four threads, and the example output now pass. The header needed a distinct polar-result type name because C types and functions share a namespace.
All 63 C API integration tests pass. The full gate is running the existing Rust tests and doctests next.
- 2026-12-23T03:18:58Z launcher: no commit for 60 s; 724 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, capi/include/ricemath_sht.h, capi/src/f32_api.rs, capi/src/f64_api.rs, capi/src/lib.rs, capi/tests/boundary.rs, capi/tests/coverage.rs.
Final: tools/gate.sh exited 0 and ended with GATE GREEN. All 63 C API integration tests and 56 C API doctests passed. The header, C99 smoke, four threads, example, no_std tests, and microcontroller build passed. No work remains in this task.
