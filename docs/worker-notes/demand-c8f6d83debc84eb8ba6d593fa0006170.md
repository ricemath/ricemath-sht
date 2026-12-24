Start: investigating gate failure 'AssertionError: vector_gradient' in Python package lint/wheel tests.
Fixed python tests: skip Rust-only fixture families and vector.rs coverage; rerunning gate.
Split vector fixtures into tests/fixtures/vector.tsv (other bindings replay values.tsv only); rerunning gate.
