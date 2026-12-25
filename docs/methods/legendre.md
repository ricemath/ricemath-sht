# Methods: legendre

## legendre_column

What it calculates: `P(l, m, x) = (-1)^m sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!) P_l^m(x)` for the degrees `l = m, m+1, ...`, where `x` is the cosine of the colatitude; no unit.

Steps the code does: (1) check `x` is finite and in [-1, 1], `m` and the last degree are at most 16384, `out` is not empty. (2) Start value for degree `m`: `(1 - x^2)^(m/2)` times the product of the factors `sqrt((2k+1)/(2k))`, with the sign `(-1)^m` and the constant `1/sqrt(4 pi)`. It is kept as a fraction and a count of powers of 2^256, because it is far below the smallest `f64` for a large `m`. (3) Upward three-term recurrence in `l` with two coefficients of each step; the running values are scaled down by 2^-256 when they pass 2^128, and the start value is scaled up while it is below 2^-128. (4) Each value is `v * 2^(256 e)`; a value below the range of `f64` gives 0. All arithmetic runs in `f64`; the result is rounded to the float type of the call.

Range and errors: `InvalidInput` names `cosine`, `m` or `out`; `Length` names an empty `out`; `out` is unchanged on an error. Source: the recurrence is the standard one for associated Legendre functions; no text of a paper was read (`read: none`), so the entry is an open gap.
