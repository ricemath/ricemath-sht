# Worker notes: demand-5f763d0f21a544a7ac5fe8ebc1a6b539

- 2026-12-23T17:15:42Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: none.
Plan: add 25 UDF rows (udf_list.h), shape helpers in xll.c, replay.c (included by harness.c), harness rows check.
Replay maps fixture R lines per function (arg order of the Rust program) to UDF calls and compares bits.
xll.c written (25 UDF shapes); next: replay.c + harness
