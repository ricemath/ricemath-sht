Read the repository plan and source rules before changes.
Fix the reported Python type and lint findings within the package scope.
Keep the C interface and numeric results unchanged.
Run the Python checks and the project gate to verify the change.
Reproduced all 30 Pyright errors. Fixed object narrowing, result casts, and lint findings; next run focused checks.
Pyright and Ruff pass. The wheel tests pass all nine checks in under one second, including fixtures, four threads and uncertainty bits. The full gate is running.
