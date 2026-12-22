# Gauss-Legendre transform timings

Each measurement uses f64 and a release build. The grid has `top + 1` rings
and `2 * top + 1` longitudes. Buffers are allocated before the clock starts.
Each transform runs once. These times are observations, not pass conditions.

| Top degree | Synthesis | Analysis |
|---|---:|---:|
| 255 | 0.399081076 s | 0.326564909 s |
| 1023 | 11.212106918 s | 12.093125023 s |
| 4095 | 606.876599805s | 423.795903217s |

All three degree measurements completed.

`tests/transform_timing.rs` is the standalone driver. It has no gate tests.
Build the library with `cargo build --offline --release`. Compile the driver
with `rustc --edition=2024 --cfg test -C opt-level=3`. Pass the release library
with `--extern ricemath_sht=target/release/libricemath_sht.rlib`. Add each release
dependency output directory with `-L dependency=<directory>`. Run the driver.

The value transforms use O(rings * top^2 + rings * n log n) work.
The uncertainty transforms square the Legendre kernels ring by ring.
This part costs O(top^3) on a grid with O(top) rings. Squared Fourier kernels
use doubled frequencies through the same private FFT.
