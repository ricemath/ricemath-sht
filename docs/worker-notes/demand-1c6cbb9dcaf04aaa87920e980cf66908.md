Start: read AGENTS.md, compare wasm/ and excel/ with C header, add missing functions.
turn ~8: read wasm/js/index.js design (SPECS table + run()). Plan: add Rust call ids 28+ in wasm/src/lib.rs, SPECS+wrappers in index.js, then excel.
wasm/src/lib.rs: ids 28-48 added, wasm built+copied. Next: index.js SPECS+wrappers+d.ts, replay tests, then excel.
wasm done: 19 fns+vector_synthesis/analysis, replay+coverage.mjs pass. Next: gate step, wasm docs, then excel/.
excel done+tests pass. Next: docs (functions.md, wasm README, CHANGELOG), gate run
docs written; running tools/gate.sh
- 2026-12-25T13:56:29Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: CHANGELOG.md, docs/excel.md, docs/expansion/spectrum-of-a-masked-sky-rs.md, docs/expansion/vector-harmonics-and-gradient-rs.md, docs/expansion/wigner-3j-and-gaunt-rs.md, docs/pages/functions.md, docs/worker-notes/demand-1c6cbb9dcaf04aaa87920e980cf66908.md, excel/generated/functions.json, excel/src/functions.ts, excel/src/register.ts, excel/tests/addin.test.ts, excel/tests/functions-new.test.ts.
- 2026-12-25T13:57:30Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: CHANGELOG.md, docs/excel.md, docs/expansion/spectrum-of-a-masked-sky-rs.md, docs/expansion/vector-harmonics-and-gradient-rs.md, docs/expansion/wigner-3j-and-gaunt-rs.md, docs/pages/functions.md, docs/worker-notes/demand-1c6cbb9dcaf04aaa87920e980cf66908.md, excel/generated/functions.json, excel/src/functions.ts, excel/src/register.ts, excel/tests/addin.test.ts, excel/tests/functions-new.test.ts.
