# SHT-PHP-1-PACKAGE-TESTS-AND-PAGE

Will build a PHP 8.2+ FFI package over ricemath-sht-capi: generator from C headers, wrapper classes, tests (coverage, replay, errors, loader, page), php/gate.sh, and php/README.md.

Why: the page still says the package is in preparation. Follow Java replay tolerances and check_pages structure. Do not touch other language folders or tools/gate.sh.

Next: read AGENTS.md, the C header, Java replay, an existing binding, and check_pages.py.
Read the C header, Java ReplayTest and check_pages. Will generate declarations, Native calls and the function table, then hand-write the loader, results, tests and page.
FFI smoke test passed: legendre, coefficient index 4, Gauss rings, scratch length 118. A short scratch buffer segfaults, so synthesis must use grid_scratch_len. Writing the generator and package next.
- 2026-12-28T00:19:03Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:20:04Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:21:07Z launcher: no commit for 60 s; 215 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:22:09Z launcher: no commit for 60 s; 277 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:23:12Z launcher: no commit for 60 s; 340 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:25:19Z launcher: no commit for 60 s; 467 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:26:21Z launcher: no commit for 60 s; 529 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:27:26Z launcher: no commit for 62 s; 594 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:28:29Z launcher: no commit for 61 s; 657 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:29:34Z launcher: no commit for 61 s; 722 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
- 2026-12-28T00:31:12Z launcher: no commit for 60 s; 820 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md.
Resumed after compaction. Struct comma parser and PERF401 extend are in gen_php.py. Native.php is stale (complex width 1, member im), which segfaults powerSpectrum. Next: ruff, regenerate, smoke power/polar/synthesis error, then php/gate.sh.
Regenerated bindings: complex width 2. Power 1.12890625 and polar 5 / 0.1 match the page. Synthesis status 2 is Length coefficients / wrong buffer length. FFI::string on the detail arrays segfaulted; Library now reads the bytes. coverage, loader, page, errors and replay (311 rows) passed. check_pages and check_lints passed. Next: bash php/gate.sh and the no-php SKIPPED path.
- 2026-12-28T00:38:11Z launcher: no commit for 60 s; 1239 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md, php/README.md, php/composer.json, php/gate.sh, php/not-in-this-package.tsv, php/src/ErrorKind.php, php/src/Library.php, php/src/Native.php, php/src/Sht.php, php/src/ShtException.php, php/src/Types.php, php/src/autoload.php.
- 2026-12-28T00:40:16Z launcher: no commit for 60 s; 1364 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md, php/README.md, php/composer.json, php/gate.sh, php/not-in-this-package.tsv, php/src/ErrorKind.php, php/src/Library.php, php/src/Native.php, php/src/Sht.php, php/src/ShtException.php, php/src/Types.php, php/src/autoload.php.
- 2026-12-28T00:42:19Z launcher: no commit for 60 s; 1488 s elapsed. Files changed so far: docs/worker-notes/demand-ef1c63a9406b43ddaf1d70fb94fc496a.md, php/README.md, php/composer.json, php/gate.sh, php/not-in-this-package.tsv, php/src/ErrorKind.php, php/src/Library.php, php/src/Native.php, php/src/Sht.php, php/src/ShtException.php, php/src/Types.php, php/src/autoload.php.
