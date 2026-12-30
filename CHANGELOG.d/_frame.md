# Changelog

## Unreleased

<!-- parts -->
- `README.md` (Install) and the crate text of `src/lib.rs` show the line for a system without the standard library, `ricemath-sht = { version = "0.1.0", default-features = false }`, and say what the feature `std` gives (nothing in the code today) and that no other feature exists. Proof: a small crate outside the repository with this path dependency built for `thumbv7em-none-eabihf` (`cargo build --target thumbv7em-none-eabihf --offline`) and finished without error.
- `csharp/pack.sh` builds the NuGet package `RiceMath.Sht` (the build and test only), checks its metadata and runs the C# fixture replay against it. `.github/workflows/nuget.yml` uploads the artifact `nuget-package` and publishes nothing.
- New pages `kotlin/README.md`, `php/README.md`, `swift/README.md` and `vb/README.md`: the package of each is in preparation. The Languages line links to them, and the gate has a step for each.
- The C shared library finds its own name, not the build folder: a program that uses it on another Mac or Linux machine starts when the library is in a standard folder or in an rpath folder.
- `NOTICE` carries the licence texts of the crates that the compiled packages contain (`tools/third_party_notices.py`, checked by the gate with `--check`). The wheel, the npm package and the Go module carry `NOTICE`, `LICENSE-MIT` and `LICENSE-APACHE` equal to the root files. `libm` is MIT only.
- Run every C integration test target in native, Alpine and emulated platform jobs, with a workflow check for new targets.
- Each user page has the mark, the language line, the footer and release notes. `README.md` has Install, Quick start, Functions and Release notes. New pages: `go/README.md` and `docs/pages/under-construction.md`. `tools/check_pages.py` checks the form of each page, and `tests/user_pages.rs` tests it.
- The emulator version step reads the `binfmt --version` text from both standard output and standard error, and prints the whole text when no version is found. `tests/binfmt_version_step.rs` runs the step with stand-in `docker` programs (left out of the package by `Cargo.toml`). The C smoke program (`capi/tests/smoke.c`) uses Windows threads under `_WIN32` and pthreads elsewhere.
- The Alpine platform job finds the one `.crate` file with star expansion on (`set +f` before the search and the `cd`), and each failed check prints its reason. The emulated jobs register QEMU with `tonistiigi/binfmt --install all` and, for s390x and powerpc64le, fail unless the emulator major version is 8 or later. `tests/platform_workflow.rs` checks both (left out of the package by `Cargo.toml`).
- The gate and the platform jobs test the unpacked crate package: `include` in `Cargo.toml` leaves out the repository tests `c_release_workflow`, `docs_power_limit`, `functions_page_intro`, `maven_workflow`, `nuget_workflow`, `release_files`, `validation_report_coverage`, `wheels_workflow` and `tests/bibliography`. They still run in `tools/gate.sh`, not on the platforms.
- Register of sources and methods (`docs/bibliography/`, `docs/methods/`), `tools/bibliography.py --check` in the gate, a `# References` part in the rustdoc of each public function, and the owner's rule of 2026-12-25 about sources in `AGENTS.md`. No result changes.
- Add `tools/check_language_functions.py` and `docs/language-coverage.md`: the gate fails when a language folder has no function of the C header and no entry in the table (Ada has no real-field `synthesis`, `analysis` or `synthesis_at`; PARTIAL).
- The gate's Ada gnatcheck step now prints each finding (file, line, column, rule) from `gnatcheck.out` when gnatcheck fails, deletes the old `gnatcheck.out` first, and prints the gnatcheck output and the path it looked for when no finding is found.
- Add the vector, Wigner 3j, Clebsch-Gordan, Gaunt and masked-sky spectrum functions to MATLAB and Octave (22 wrappers made by `tools/matlab/gen_mex.py`), with a coverage test of the C header. Fix the output length of `divergence`, `vertical_curl` and `vector_analysis` in the MATLAB wrappers (the C library needs (top+1)(top+2)/2 coefficients).
- Add 24 UDFs to the Excel XLL (`excel-xll/`): Wigner 3j, Clebsch-Gordan, Gaunt, mask, vector, Laplacian and cap functions, with the `_U` forms `DECOUPLE_U`, `LAPLACIAN_U`, `INVERSE_LAPLACIAN_U` and `GAUSSIAN_SMOOTH_U`, a replay of the Wigner, masked and vector fixtures, and a coverage test of the C header.
- Add the vector, Wigner 3j, Clebsch-Gordan, Gaunt and masked-sky spectrum functions to the JavaScript package (`wasm/`) and the Excel add-in (`excel/`), with a coverage test of the C header for each.
- Add `docs/benchmarks.md`: a 4-ring AVX2 Legendre kernel was less than 1.25 times as fast, so it is not in the crate.
- Add the Wigner 3j, Clebsch-Gordan and Gaunt functions to the Ada library (package `Wigner_3J`).
- Add the masked-sky spectrum functions to the Ada library (package `Masked`).
- Add the vector harmonics, gradient, divergence, curl and Laplacian functions to the Ada library (package `Vector`).
- Add the vector harmonics, gradient, Laplacian, Wigner 3j, Clebsch-Gordan, Gaunt and masked-sky spectrum functions to the Go module.
- Add the vector, Wigner and mask functions to the C library, C#, Java and Python (26 functions, with a `float` form where it exists).
- Add the Fortran user page fortran/README.md and a checker for the user pages, tools/check_pages.py.
- Run the wasm tests in the gate, fix the length of complex inputs in the JavaScript binding and add a user page for JavaScript.
- Add the power spectrum of a masked scalar field: mask coupling matrix, binning, solve with exact uncertainty, and an apodised cap mask (Rust).
- Add the COBOL binding in cobol/ over the C library, tested with the fixtures of the repository.
- Add Wigner 3j symbols, a fill of all third degrees by recurrence, Clebsch-Gordan and Gaunt coefficients for degrees through 1023 (Rust).
- The wheels and release-ci workflows call their own copies of the platform workflows; a test checks that each `uses:` line is local or pinned to a full commit id.

## 0.1.0 - 2026-12-24

- Add vector harmonics, gradient, divergence, vertical curl, Laplacian and Gaussian smoothing on the sphere (Rust).
- Add prebuilt C library archives for six platforms, with one SHA256SUMS file for each release.
- Add pyrmathsht for Python 3.10 or later, with no Python dependencies.
- Add offline wheels with the C library, typed functions and structured errors.
- Add four-thread fixture replay and uncertainty bit checks to the gate.

- Add Wigner matrices through degree 1024 and degree-local coefficient rotations.
- Add spin-weighted functions, transforms with exact uncertainty on the equal-area grid, and equal-area rings.
- Add exact rotation covariance and angular power with derivative uncertainty and noise bias.

- Add equiangular ring weights and transforms with exact uncertainty propagation.

- Add Gauss-Legendre synthesis and analysis with a private FFT.
- Add exact variance propagation and real/imaginary covariance.

- `legendre_column` and `legendre_value`: orthonormal associated Legendre functions, stable to degree 4096.
- Seed: `gauss_legendre_rings`, `polar`, types `Complex` and `ComplexVariance`, the error type, the fixtures and the gate.

- Add the C99 library with f64 and f32 exports for all operations.
- Add a generated header, fixture replay, error checks and a four-thread C test.
- Share the C boundary code and test cases across both float types.
- Add C build and link instructions and a checked example.

- Add the Java binding in java/ with the Foreign Function and Memory API, replay tests, a coverage test and a user page.
