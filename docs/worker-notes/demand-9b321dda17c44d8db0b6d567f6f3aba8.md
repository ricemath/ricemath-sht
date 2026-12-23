Plan: extend tools/matlab/gen_mex.py so slice/buffer functions are bound (second gateway table, per-function generated C call functions).
Helpers (vector in/out, length rule, overflow) go in matlab/src/mex_core.c; wrappers return [out...] column vectors.
Tests: matlab/tests/test_shapes.m, expected bits from the fixture_results run of the Rust core.
Turn 8: read all sources; starting generator edit.
