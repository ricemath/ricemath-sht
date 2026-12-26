# Methods: rotation

## wigner_d

What it calculates: the real matrix `d^l_ab(beta)` of the Wigner small-d function for the degree `l`, orders `a, b` from `-l` to `l`, written row by row; `beta` is in radians; no unit. Each row has unit norm.

Steps the code does: for each row `a`, a scaled three-term recurrence in `b` runs inward from both ends of the row and the two runs join near `b = a cos(beta)`; the rows are scaled so that no value overflows and then normalised to unit norm. Work and size are O(l^2). Range and errors: `l` at most 1024; `beta` finite; `out` must have exactly `(2l+1)^2` items; `InvalidInput` names `l`, `beta` or `out`, and `out` is unchanged on an error. Source: Goldberg et al. 1967 is named in PROVENANCE.md but was not read (`read: none`); the recurrence is not derived here, so the entry is an open gap.

## rotate

What it calculates: the coefficients `a_lm` of a real map after a turn by the Euler angles `alpha, beta, gamma` (radians), in place: `a'_(l a) = sum_b D_ab a_(l b)` with `D_ab = exp(-i a alpha) d^l_ab(beta) exp(-i b gamma)`.

Steps the code does: for each degree `l` it computes the `wigner_d` table of the degree, forms for each stored order `m >= 0` the sum over `k` of the kernel of the positive `k` and the kernel of `-k` (the sign `(-1)^k` is the real-map symmetry `a_(l,-k) = (-1)^k conj(a_lk)`), applies it to the stored values, and writes the non-negative orders back. Each degree uses only its own input. Scratch needs `(2 top + 1)^2 + 2 (top + 1)` real items; work is O(top^3); `top` is at most 1024. Errors: `InvalidInput` names `coefficients`, `top`, an angle or `scratch`; `coefficients` are unchanged on an error. Uncertainty form `rotate_u`: the map is linear, so the variance of each rotated part is the sum of the squared kernel values times the input variances, using the full real-map kernel; the values have the bits of `rotate`. Source: Goldberg et al. 1967 is named but was not read; open gap.

## power_spectrum

What it calculates: `C_l = (|a_l0|^2 + 2 sum_(m>0) |a_lm|^2) / (2l + 1)` for each degree `l` from 0 to `top`, in the square of the unit of the map.

Steps the code does: for each degree it adds `|a_l0|^2` (the imaginary part at order 0 is zero), twice the sum of `|a_lm|^2` over `m > 0`, and divides by `2l + 1`. Errors: `InvalidInput`/`Length` names `top`, `coefficients` or `out`; `out` is unchanged on an error. Definition: this is the mean squared coefficient of a degree, with the factor 2 because a real map stores only the non-negative orders. Uncertainty form `power_spectrum_u`: with the weight `w = 1/(2l+1)` for `m = 0` and `2/(2l+1)` for `m > 0`, each stored part `p` of a coefficient has `d C_l/dp = 2 w p`. The code takes the variance `sum (2 w p sigma_p)^2` over the independent parts (the imaginary part at order 0 counts as 0) and the noise bias `sum w sigma_p^2`. Cosmic variance is not included.
