I will read the plan and permitted repository sources.
I will add the R package with C wrappers and tests for the header functions.
I will update the user pages and gate, then run the required checks.
I will keep all language files under r/ and use no outside source.

Read the header and Python binding. Added the first R contract tests; the package is absent, as expected. Next add the native bridge and R API.

Added the registered f64 and f32 bridge and array API. The first package install is running. Next replay fixtures and compare every operation with the C library.

The native package compiles and links to the static C library. No page checker exists. Next add fixture replay, C parity cases and package help.
