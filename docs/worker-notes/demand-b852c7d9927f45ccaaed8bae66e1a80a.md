I will inspect the documented degree-limit timing test and any other test time assertions.
I will guard only timing setup and assertions on native x86_64/aarch64, preserving result checks everywhere.
Then I will run the focused Rust test and report if the broader gate remains unavailable.
Scanned tests/, capi/tests/, and wasm/tests/: only two assertions enforce 60 seconds; other elapsed readings are informational benchmarks.
The two 60-second checks now compile only on x86_64/aarch64, while their workload and result assertions still run on all architectures.
Both focused release tests passed; the full gate is explicitly prohibited in this run. Final review complete.
