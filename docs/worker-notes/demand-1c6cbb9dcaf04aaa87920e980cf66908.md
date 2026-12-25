Start: read AGENTS.md, compare wasm/ and excel/ with C header, add missing functions.
turn ~8: read wasm/js/index.js design (SPECS table + run()). Plan: add Rust call ids 28+ in wasm/src/lib.rs, SPECS+wrappers in index.js, then excel.
wasm/src/lib.rs: ids 28-48 added, wasm built+copied. Next: index.js SPECS+wrappers+d.ts, replay tests, then excel.
wasm done: 19 fns+vector_synthesis/analysis, replay+coverage.mjs pass. Next: gate step, wasm docs, then excel/.
excel done+tests pass. Next: docs (functions.md, wasm README, CHANGELOG), gate run
docs written; running tools/gate.sh
