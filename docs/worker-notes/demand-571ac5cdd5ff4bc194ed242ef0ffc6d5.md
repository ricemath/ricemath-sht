I will check the retained uncertainty implementation and its acceptance tests.
I will reproduce the retained review failures with focused checks.
I will fix gaps within the task scope and preserve generated fixtures.
I will run focused checks only; the factory runs the full gate.
The mark, bibliography and lint checks pass. I traced retained replay messages to PHP tests and will reproduce that gate step.
Reproduced the PHP page failure after replay and error tests passed. Fixed its absence table and footer, and made package archive selection exact.
PHP gate now passes, including all 311 replay rows, error tests, loader, page and example. Added a package archive regression test for sibling, stale and missing archives.
Focused Rust checks pass: 21 tests across uncertainty marks, masked functions, validation coverage, package archive selection and gate helpers. The bin_spectrum_u doctest also passes.
Final: PHP gate, 21 focused Rust tests, the uncertainty doctest, workspace Clippy, formatting, generators, bibliography, lint, specs, fixtures, pages and basics pass. Full gate is reserved for the factory under the session rule.
