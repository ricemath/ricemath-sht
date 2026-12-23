Plan: extend tools/matlab/gen_mex.py so slice/buffer functions are bound (second gateway table, per-function generated C call functions).
Helpers (vector in/out, length rule, overflow) go in matlab/src/mex_core.c; wrappers return [out...] column vectors.
Tests: matlab/tests/test_shapes.m, expected bits from the fixture_results run of the Rust core.
Turn 8: read all sources; starting generator edit.
- 2026-12-23T20:59:08Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-9b321dda17c44d8db0b6d567f6f3aba8.md.
