Read the repository plan and source rules before changes.
Fix the reported Python type and lint findings within the package scope.
Keep the C interface and numeric results unchanged.
Run the Python checks and the project gate to verify the change.
Reproduced all 30 Pyright errors. Fixed object narrowing, result casts, and lint findings; next run focused checks.
Pyright and Ruff pass. The wheel tests pass all nine checks in under one second, including fixtures, four threads and uncertainty bits. The full gate is running.
Refurb and Vulture pass with no findings. The gate passed C checks and all Python wheel tests; Rust tests are in progress. Mypy is not installed, so the gate skipped it.
The workspace tests and C ABI bit comparisons passed. The gate is running the no_std tests, then documentation and target checks.
Finished: all reported findings are fixed. Pyright, Ruff, Refurb and Vulture pass. The full offline gate exited 0 and ended with GATE GREEN.
