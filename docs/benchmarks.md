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
