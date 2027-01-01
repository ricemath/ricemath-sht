# Benchmarks

## Synthesis: vector kernel for the Legendre recurrence

Question: does a kernel that advances 4 rings at once (AVX2, `f64`) make `synthesis` at least
1.25 times as fast?

Method. `cargo test --release --test bench_synthesis -- --ignored --nocapture` on a Gauss-Legendre
grid with `top + 1` rings and `2 top + 1` longitudes. The best of 5 runs is kept. A prototype
kernel was built with the cargo feature `simd`: four rings in one AVX2 register, the same
operations in the same order, no fused multiply-add, the rescale by 2^256 as a compare and a
select for each lane, and the sums over degrees in the same order. Its output had the same
`to_bits()` as the one-ring code for the top degrees 0, 1, 2, 7, 63 and 255 on Gauss-Legendre,
Clenshaw-Curtis and Fejer grids, in `f64` and `f32`.

Processor: Intel Xeon E5-2699 v4 (AVX2). Rust: rustc 1.100.1. Date: 2026-12-25.
The machine was busy (load average about 67 on 8 cores), so the numbers are rough.

| top degree | one-ring code (ms) | AVX2 kernel (ms) | ratio |
|-----------:|-------------------:|-----------------:|------:|
| 63         | 2.74               | 2.93             | 0.93  |
| 255        | 84.3               | 76.4             | 1.10  |

Repeated runs of both builds gave ratios between 0.9 and 1.1. The kernel is well below 1.25
times as fast, so it was not kept. Most of the time is not in the recurrence chain: the table
coefficients, the per-degree sums and the Fourier step take a large share.

Single run of the one-ring code, `f64`, on the same machine (`tests/bench_synthesis.rs`): top degree 1023 took 4.6 s (5.1 s in an earlier run), and top degree 4095 took 302 s. These numbers are not a pass condition.

No vector kernel is planned for this function.

## Batch calls and SIMD candidates

Question: which plain `f64` functions does a user call once for each row of a table, so that a
`<name>_batch` call would save the cost of a loop in a slow language?

Choice: none. No batch call is added in this task, and `tests/batch.rs` and `src/batch.rs` are
not made.

Reason. This library works on whole arrays. `synthesis`, `analysis`, `rotate`, `power_spectrum`,
the `spin_*` and vector functions, the masked functions and `wigner_3j_all` take a whole map or
a whole list of coefficients and write a whole result. They already do their loop inside the
library, so a user makes one call for the table. The few functions with a point result
(`legendre_value`, `spin_value`, `synthesis_at`, `wigner_3j`, `clebsch_gordan`, `gaunt`) each run a
recurrence over the degree and take integer indices that choose the work. Their cost for one
point is a loop of many steps, not a single formula, and a table of rows with different indices
has no common shape for a batch call. `polar` takes a complex value and a variance, and returns
a struct with an error code for each call. No function has the form of a cheap formula that a
table loop would dominate.

SIMD decision for each candidate. This run measured no speed, so the table has no speed.

| Function | SIMD candidate | Reason |
|----------|----------------|--------|
| `synthesis`, `analysis` | no (already measured above) | Legendre recurrence and sums over degrees; the prototype was not faster. |
| `legendre_value`, `legendre_column`, `spin_value`, `spin_column` | no | A recurrence with a data-dependent rescale; each step depends on the one before. |
| `synthesis_at`, `wigner_d`, `rotate` | no | Use `sin`, `cos` and `sqrt` from libm besides the recurrence. |
| `power_spectrum` | yes | A sum over an array of products. The sum order must stay the same to keep the bits. |
| `polar` | no | Uses `atan2`, `sqrt` and `hypot`, which are not a fixed sequence of basic operations. |
| `wigner_3j`, `clebsch_gordan`, `gaunt` | no | Recurrences over integer indices with `ln_gamma`-style and square root terms. |
