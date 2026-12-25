# Wigner 3j symbols and Gaunt coefficients (Rust)

Source: derived from the definition of the 3j symbol as the coupling of three angular momenta. The method is the three-term recurrence of the symbol in its third degree (`read: none`, `locator: missing`). No paper and no code of another library was read. No constant from memory. The reference values use the Racah sum (`tools/oracle/gen_wigner.py`), which shares no code with the crate.

## New signatures (generic over `T: Float`; degrees `usize`, orders `isize`)

- `wigner_3j(j1: usize, j2: usize, j3: usize, m1: isize, m2: isize, m3: isize) -> Result<T, Error>`
- `wigner_3j_range(j1: usize, j2: usize, m1: isize, m2: isize) -> Result<(usize, usize), Error>`: `(j3_min, count)`, not generic
- `wigner_3j_all(j1: usize, j2: usize, m1: isize, m2: isize, out: &mut [T]) -> Result<usize, Error>`: `out[i]` is `(j1 j2 j3; m1 m2 -m1-m2)` for `j3 = j3_min + i`; the result is `j3_min`; `out.len()` must equal `count`
- `clebsch_gordan(j1: usize, m1: isize, j2: usize, m2: isize, j: usize, m: isize) -> Result<T, Error>`: `(-1)^(j1-j2+m) sqrt(2j+1) (j1 j2 j; m1 m2 -m)`
- `gaunt(l1: usize, l2: usize, l3: usize, m1: isize, m2: isize, m3: isize) -> Result<T, Error>`: the integral of `Y1 Y2 Y3` (no conjugate)

Limits: `j1`, `j2`, `l1`, `l2` at most 1023; `j3`, `j`, `l3` at most 2046; `|m| <= j` for each column. A forbidden combination (orders not summing to 0, triangle rule, odd `l1+l2+l3` for `gaunt`, odd sum with all orders 0) gives 0. Errors: `InvalidInput` naming the argument (`j1`, `j2`, `j3`, `j`, `l1`, `l2`, `l3`, `m1`, `m2`, `m3`, `m`) and `Length` naming `out`.

## Method

For fixed `j1`, `j2`, `m1`, `m2` the symbols obey `j E(j+1) f(j+1) + F(j) f(j) + (j+1) E(j) f(j-1) = 0`. The run goes up from the smallest `j3` and down from the largest and joins inside the oscillating range, with rescaling by 1e-100 when a value passes 1e100. The sum rule `sum (2 j3 + 1) f^2 = 1` fixes the size. The sign of the value at the largest `j3` is `(-1)^(j1 - j2 - m3)`. For `j3_min = 0` the second value is `m1 / sqrt(j1 (j1 + 1))` times the first. Work is `f64` inside; results are rounded to the float type. A local `f64` array of 2047 values (about 16 kB of stack) holds the family: no allocation.

## Measured accuracy (tests/wigner3j.rs, fixtures in tests/fixtures/wigner.tsv)

- Largest degree tested: 1000 (`j1 = j2 = 1000`, `j3` up to 2000, and Gaunt with `l = 1000`), against mpmath Racah sums at 900 digits.
- `f64`: absolute error at most 1e-14 for every reference value (the measured worst case is below 1e-15). `f32`: within 4 times the `f32` epsilon.
- Exact values: 240 symbols with degrees up to 8 equal the sign times the square root of an exact rational from the Racah sum in integer arithmetic.
- Sum rules: orthogonality over `(j3, m3)` and over `(m1, m2)`; normalisation to 1e-12 at degree 1000.
- Symmetry: exchange of columns (sign `(-1)^(j1+j2+j3)`), cyclic permutation, and `m -> -m`.
- Gaunt reference values with `l <= 5` are also checked in the generator against a numerical integral of three harmonics.

## Left out

- `_u` forms: all inputs are integers, so there is no first-order rule to carry.
- A caller-supplied work slice: the family array is on the stack (16 kB) so the plain call has no extra argument.
- A `gaunt_all` and a `clebsch_gordan_all` fill: they can be built from `wigner_3j_all` and are left to a later task.
- Other languages (`capi/`, `python/`, ...): later tasks.

## Languages now

Rust, Go (`go/`) and Ada (`ada/`, native ports, tested with the same reference files) have these functions. C, C#, Java and Python have them through the C library. Other bindings may have them too: see the binding's own page. WebAssembly (`wasm/`) and the Excel add-in (`excel/`) have them too.
