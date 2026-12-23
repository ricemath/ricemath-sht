Plan: edit matlab/src/ricemath_sht_call.m (two-output form via try/catch of the MEX error), add matlab/tests/test_errors.m and test_replay.m.
Why: only these three files may change; generated wrappers have one output, so the err form is tested through ricemath_sht_call and replay uses the wrappers with one output.
Status code comes from the error identifier; detail argument from the message prefix.
- 2026-12-23T22:23:50Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-09f1b5b7bd6648f1b2baa458f4d2ef41.md.
