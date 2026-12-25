# Worker notes SHT-GATE-SHOWS-THE-GNATCHECK-FINDINGS
Plan: make the gnatcheck gate step print findings from gnatcheck.out (file, line, rule) on failure, delete old gnatcheck.out first.
Look for the same repair in aerobasic/conv libraries and copy its pattern.
Checksum file of tools/gate.sh and CHANGELOG line to update.
Tested block with fake gnatcheck (/tmp/gnatcheck-test): find, stale-file, ok cases pass. Real gnatcheck not installed here: real-rule proof not run.
