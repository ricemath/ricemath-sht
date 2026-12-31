Implement generated JavaScript number forms from the shared register.
Check existing wasm bindings and preserve their names and plain behavior.
Start with focused failing coverage, then generate forms, types, and page.
Run focused tests and lint commands; leave the full gate for merge checks.
Coverage failed as expected before implementation. Added generated wrappers and shared conversions; checking types and edge cases next.
Generated exports and strict TypeScript pass. Replacing stale C coverage exceptions with Ratio aliases; adding every-form examples and boundary checks.
Every-form examples and conversion edge tests are written. Added page and method notes; focused tests and lint checks are running.
