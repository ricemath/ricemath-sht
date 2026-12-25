# Power spectrum of a masked sky (Rust)

Source: derived from the definition of the spectrum of a field times a mask and the Gaunt coefficient of the product of two harmonics. The method is a coupling matrix with a Gauss-Jordan solve (`read: none`, `locator: missing`). No paper and no code of another library was read. No constant from memory. Reference values come from `tools/oracle/gen_masked.py` (mpmath, 40 digits), which shares no code with the crate and uses direct quadrature of the triple Legendre integral, not the 3j symbol.

## Convention of W

`W(l) = (|a_l0|^2 + 2 sum_(m>0) |a_lm|^2) / (2 l + 1)` for the orthonormal coefficients of the mask (the output of `power_spectrum`). The mask 1 has `W(0) = 4 pi`. `M(l1, l2) = (2 l2 + 1) / (4 pi) sum_l3 (2 l3 + 1) W(l3) (l1 l2 l3; 0 0 0)^2`. Binned: `K(b, c) = mean over l1 in b of sum over l2 in c of M(l1, l2)`; the sky spectrum is constant in a bin.

## New signatures (generic over `T: Float`; `top`, degrees and edges `usize`)

- `mask_coupling(w: &[T], top: usize, out: &mut [T]) -> Result<(), Error>`: `out[l1 * (top + 1) + l2]`; `top <= 1023`
- `bin_matrix(m: &[T], top: usize, edges: &[usize], out: &mut [T]) -> Result<(), Error>`
- `bin_spectrum(c: &[T], edges: &[usize], out: &mut [T]) -> Result<(), Error>`
- `decouple_work_len(n: usize) -> usize` (const): `2 n^2`
- `decouple(k: &[T], n: usize, c: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), Error>`
- `decouple_u(k: &[T], n: usize, c: &[T], std_dev: &[T], work: &mut [f64], out: &mut [T], uncertainty: &mut [T]) -> Result<(), Error>`
- `apodised_cap(theta: T, radius: T, width: T) -> Result<T, Error>`
- `apodised_cap_work_len(top: usize) -> usize` (const): `2 (2 top + 32) + 2 (top + 1)`
- `apodised_cap_spectrum(radius: T, width: T, top: usize, work: &mut [f64], out: &mut [T]) -> Result<(), Error>`: `top <= 2046`

Errors: `InvalidInput` naming `top`, `w`, `edges`, `n`, `k`, `std_dev`, `theta`, `radius`, `width`; `Length` naming `m`, `c`, `out`, `work`, `std_dev`, `uncertainty`. A matrix that cannot be solved (condition number in the infinity norm above `1 / sqrt(eps)` of `f64`, about 6.7e7, or a pivot at rounding level) gives `InvalidInput` naming `k`, with the reason "use wider bins".

## Measured accuracy (tests/masked.rs, fixtures in tests/fixtures/masked.tsv)

- Cap spectrum against the mpmath integral: absolute error at most 1e-10 (tested limit), degrees up to 10.
- Coupling matrix against direct quadrature of the triple Legendre integral: at most 1e-12 in `f64` (tested limit); `f32` within 1e-5.
- The mask 1 gives the unit matrix to 1e-11 at `top = 12`, also through `apodised_cap_spectrum`.
- Solve against mpmath LU: at most 1e-13. `decouple_u` equals the finite shift of each input by its deviation, to 1e-12.
- Ensemble: seed `0x9E3779B97F4A7C15`, 600 maps at `top = 8` with a cap of radius 1.2 and width 0.4 (Gauss-Legendre grid, 48 rings), three bins `[0,3) [3,6) [6,9)`, spectrum constant in each bin. The decoupled mean agrees with the input within 5 times the standard error of the ensemble in each bin, and the standard error is below 10 % of the value.

## Left out

- `_u` forms of `mask_coupling`, `bin_matrix`, `bin_spectrum` and the cap functions: their inputs are exact numbers or settings, so there is no first-order rule to carry. `decouple_u` has the exact linear rule.
- Polarised fields and spin: the task asks for scalar fields only.
- Bin weights other than the plain mean, and a mask from a map (use `analysis` and `power_spectrum` to get `W`).
- A spectrum that varies inside a bin: the binned solve assumes it is constant, and a steep spectrum in wide bins gives a bias.
- Other languages (`capi/`, `python/`, ...): later tasks. PLAN.md has no "later" list, so no item was removed there; the new row is in its function list.

## Languages now

Rust, Go (`go/`) and Ada (`ada/`, package `Masked`, native ports, tested with the same reference files) have these functions. C, C#, Java and Python have them through the C library. Other bindings may have them too: see the binding's own page. WebAssembly (`wasm/`) and the Excel add-in (`excel/`) have them too.
