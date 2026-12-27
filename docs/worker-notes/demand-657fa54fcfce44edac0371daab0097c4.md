Read the plan and source rules before edits.
Fix the reported oracle-generator type error within the test-only scope.
Check the existing statement tests and run the project gate.
Keep the task plan and numerical fixture values unchanged by hand.
Reproduced the pyright error. Changed joined to accept a read-only Sequence; runtime values stay the same. Next run type checks, statement tests, and the gate.
