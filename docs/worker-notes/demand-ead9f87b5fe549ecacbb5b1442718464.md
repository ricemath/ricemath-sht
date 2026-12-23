Read the plan and source rules before changes.
Fix the C header generator lint findings and reduce repeated C API code.
Keep all public exports and fixture checks. Run focused tests and the project gate.
Record the final checks and any work that remains.
Baseline: all 63 C API tests pass. Refurb confirms four FURB109 findings. Share precision code next.
Shared the boundary bodies and precision test bodies. The generated C header is unchanged. Focused tests and Clippy are running.
All 63 focused tests, Clippy, and Refurb pass. The gate stops on a Python lint pair mismatch; inspect and fix the generator without changing lint rules.
Fixed the loop capture lint. Indenting the shared macro exposed a header parser assumption; permit whitespace before structure braces and recheck the unchanged header.
The gate passed C99 smoke, four threads, sanitizers, and the documented output. Refurb is clean. Rust tests and docs are still running.
Done: tools/gate.sh exits 0 and ends GATE GREEN. All 63 C API tests and 56 C API doc examples pass. Refurb and the header check pass.
The C API source, header, generator, and guide total 2757 lines. Both precision modules share bindings.rs; export tests share support/cases.rs and support/replay.rs.
