Implement generated JavaScript number forms from the shared register.
Check existing wasm bindings and preserve their names and plain behavior.
Start with focused failing coverage, then generate forms, types, and page.
Run focused tests and lint commands; leave the full gate for merge checks.
Coverage failed as expected before implementation. Added generated wrappers and shared conversions; checking types and edge cases next.
Generated exports and strict TypeScript pass. Replacing stale C coverage exceptions with Ratio aliases; adding every-form examples and boundary checks.
Every-form examples and conversion edge tests are written. Added page and method notes; focused tests and lint checks are running.
61 focused tests passed; corrected the documented output from an actual call. Built current wasm, and plain fixture replay plus offline package tests are next.
Rust formatting, workspace clippy with -D warnings, full Python lint selection, lint-standard checks, bibliography, and repository basics pass. No native signatures or fixtures changed.
Package verification initially hit the read-only default npm cache. Rerunning with a temporary cache; removed generated trailing blank lines.
Finished: all 64 focused Node tests pass in 2 seconds, including plain fixture replay and offline package installation. Generator, strict TypeScript, formatting, Clippy, Ruff, lint-standard, bibliography, basics, and diff checks pass. Full gate remains for merge tests as required.
