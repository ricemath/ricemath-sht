# Methods: masked

Convention: the mask spectrum is `W(l) = (|a_l0|^2 + 2 sum_(m>0) |a_lm|^2)/(2l+1)`, the same as `power_spectrum`. The expected spectrum of the field times the mask is `<C~(l1)> = sum_(l2) M(l1, l2) C(l2)` with `M(l1, l2) = (2 l2 + 1)/(4 pi) sum_(l3) (2 l3 + 1) W(l3) (l1 l2 l3; 0 0 0)^2`.

## mask_coupling

What it calculates: the matrix `M(l1, l2)` above for the degrees `0..=top`, row by row in `out` (`(top+1)^2` values, no unit). Steps: for each pair `l1 <= l2` the 3j symbols `(l1 l2 l3; 0 0 0)` for all `l3` come from one call of `wigner_3j_all`; the sum `S = sum_(l3) (2 l3 + 1) W(l3) f(l3)^2` runs over the allowed degrees (a degree beyond `w.len()` counts as 0). `M(l1, l2)` is `(2 l2 + 1)/(4 pi) S` and the mirrored entry `M(l2, l1)` is `(2 l1 + 1)/(4 pi) S`. A mask equal to 1 gives the unit matrix. Errors: `InvalidInput` for an empty `w`, a `w` that is not finite or is negative, or `top` above 1023; `Length` names `out`. The derivation (product of two harmonics and the Gaunt coefficient) is only stated; open gap.

## bin_matrix

What it calculates: `K(b, c) = (1/n_b) sum over l1 in b and l2 in c of M(l1, l2)`, where bin `b` holds the degrees `edges[b] .. edges[b+1]` and `n_b` is their number. Derivation: the binned estimate is the mean of `C~(l)` over a bin and the true spectrum is taken as constant `C_c` inside each bin `c`; putting `C(l2) = C_c` into `<C~(l1)> = sum M C` and averaging over `l1` in `b` gives `K`. Errors: `InvalidInput` for edges that do not rise or a last edge above `top+1`; `Length` names `m` or `out`.

## bin_spectrum

`out[b]` is the mean of `c[l]` for `l` in `edges[b] .. edges[b+1]`, in the unit of `c`. A definition (the arithmetic mean). Errors: `InvalidInput` for edges that do not rise or a last edge above `c.len()`; `Length` names `out`.

## decouple_work_len

The length of `work`: `2 n^2` for `n` bins. A definition from the code: the rows `[K | I]` of the elimination.

## decouple

What it calculates: the corrected binned spectrum `x` that solves `K x = c`. Steps: build the rows `[K | I]` of size `n` by `2n` in `work` (`f64`); Gauss-Jordan elimination with partial pivoting; refuse a matrix whose condition number (infinity norm, from `K` and the inverse) is above `1/sqrt(epsilon)` of `f64`, about 6.7e7, because more than half of the digits would be lost; multiply the inverse by `c`. Errors: `InvalidInput` (the message asks for wider bins) and `Length` for `k`, `c`, `work`, `out`; `out` is unchanged on an error. Uncertainty form `decouple_u`: the solve is linear, `u(x_i)^2 = sum_j (K^-1)_ij^2 u(c_j)^2` for independent `c_j` and exact `K`; the values equal those of `decouple` bit for bit. No source is named; open gap.

## apodised_cap_work_len

The length of `work` of `apodised_cap_spectrum`: `2 (2 top + 32) + 2 (top + 1)` `f64` items (the nodes and weights of the quadrature, and the Legendre values). A definition from the code.

## apodised_cap

What it calculates: the mask value at the colatitude `theta` (radians) for a cap about the pole: 1 for `theta <= radius - width`, 0 for `theta >= radius`, and `(1 + cos(pi (theta - radius + width)/width))/2` between. With `width = 0` the edge is sharp (1 up to `radius`). No unit. Errors: `InvalidInput` for a `theta` that is not finite or not in `[0, pi]`, or a `radius` or `width` that is not valid (`width` must be in `[0, radius]`). A definition of the mask.

## apodised_cap_spectrum

What it calculates: `W(l)` for `l` in `0..=top` for the cap of `apodised_cap`. The mask is symmetric about the pole, so only `m = 0` remains: `a_l0 = 2 pi` times the integral of the mask times `Y_l0` over `sin(theta) d theta`, and `W(l) = a_l0^2/(2l+1)`. The integral uses Gauss-Legendre quadrature in `theta` on the two smooth pieces of the mask, with `2 top + 32` nodes each. `top` is at most 2046; `W` has the unit of the mask squared. No source is named; open gap.
