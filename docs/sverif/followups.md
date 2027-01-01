# SVERIF follow-ups

Grade B (recheck 4). Only finding S1 is open.

## Open

- D5.13: no test compares each binding with the Rust call for 10 new oracle points per function. Add a generated-point replay for each binding. Needs a built C library, wasm build and Go toolchain.
- D7.2: no test or list gives a reason for each tolerance. Compare each tolerance constant with the `validation` of its spec and write the reason.

## Limits (cannot be closed here)

- D1.8: the upstream function lists of scipy.special and FastTransforms.jl are not available offline. The row keeps grade B until a run has those lists.
- D7.7: `cargo-mutants` is not installed. The row keeps grade B until a run has it.

## Not checked again in recheck 4

- `go test ./cgo` and `node wasm/tests/replay.mjs`: their build products are absent in this checkout. Run them in a run that has the builds.
