Read the repository rules and verification findings before making changes.
Reproduce the retained Perl error-message failures with focused tests.
Repair the cause and record proof for each affected finding.
Run focused checks; the full gate belongs to merge tests in this run.

The retained Perl assertions use the old generic length reason. Initial prove lacked the gate Perl module path; use the declared gate environment and build the C library next.
The Rust repair suite passed all 8 tests and C boundary checks passed all 5. The release C build is still running; the Perl test needs that library before reproduction.
Reproduced all three retained failures against the release C library: found sizes 1 and expected sizes 2, 25 and 4. Updated exact Perl assertions and added the three f32 cases; numeric fixture values are unchanged.
Focused Perl tests now pass 394 checks. Rust SVERIF passed 78 with one debug-only resource skip; fixture, bibliography and C-header checks passed. Checking Perl style and the release-only rotation test next.
Finished: repaired the three retained Perl assertions, added f32 coverage, and recorded acceptance evidence. Perl style checks passed; the release-only rotation test passed in 8.36 seconds. Full gate remains for merge checks as required.
