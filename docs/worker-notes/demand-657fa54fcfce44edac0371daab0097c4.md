Read the plan and source rules before edits.
Fix the reported oracle-generator type error within the test-only scope.
Check the existing statement tests and run the project gate.
Keep the task plan and numerical fixture values unchanged by hand.
Reproduced the pyright error. Changed joined to accept a read-only Sequence; runtime values stay the same. Next run type checks, statement tests, and the gate.
Pyright reports zero errors and Ruff passes. The focused SVERIF suite passes: 62 passed, 8 ignored, 7.07 seconds. The full gate and release maximum-degree test are running.
The release maximum-degree rotation test passes in 12.76 seconds. The gate has passed Rust lint, C, WebAssembly, and Python checks and is proceeding through the bindings.
