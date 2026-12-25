# Methods: transform

All functions here work on a real map on a complete ring grid. Coefficients are stored with the order `m` first, then the degree `l`, for `0 <= m <= l <= top`. The imaginary part at order 0 must be zero.

## coefficient_index

What it calculates: the position of the coefficient of degree `l` and order `m` in the array. Equation: `index = offset(m) + (l - m)` with `offset(m) = m (2 top + 3 - m) / 2`; the array has `(top+1)(top+2)/2` items. Steps: check `top` against the degree limit, `l <= top` and `m <= l`, then evaluate. Errors: `InvalidInput` names `top`, `l` or `m`. Source: a definition of a layout; nothing to derive.

## Grid::scratch_len

What it calculates: the number of real scratch items of every transform (the plain and the uncertainty forms) for a grid with `r` rings, `n` longitudes and top degree `top`. Equation: `2r + (top+1) + 2n + 4 nextpow2(2n - 1) + start_len(top) + table_len(top) + STATE_LEN r + 2 r (top+1)`, where the three named terms are the sizes of the tables that the code keeps (the start factors, the table of one order, the start state of each ring: `9 (top+1)` and `4 r` in total). Steps: check the grid (`top+1` Gauss or `2(top+1)` equiangular rings, at least `2 top + 1` longitudes, counts at most 65535), then add the terms. Errors: `InvalidInput` names `top` or `grid`. Source: a definition of a buffer size, counted from the code.

## synthesis_at

What it calculates: the value of a real map at the longitude `phi` and cosine `x`: `f = a_l0 Y_l0(x) + 2 Re sum_(m>0) a_lm Y_lm(x, phi)` summed over the degrees and orders, where `Y_lm = P(l, m, x) e^(i m phi)` and `P` is the function of `legendre_column`. Steps: check the inputs; for each order `m` and degree `l` call `legendre_value`, multiply by the cosine and sine of `m phi`, and add (twice for `m > 0`). Errors: `InvalidInput` names `top`, `coefficients`, `longitude` or `cosine`. Source: Schaeffer 2013 is named but was not read; the entry is an open gap.

## synthesis

What it calculates: the samples `f(x_i, phi_j)` of a real map on each ring `i` and longitude `j` from the coefficients. Steps: for each ring, compute the columns of `legendre_column` for every order; for each order `m` sum `sum_l a_lm P(l, m, x_i)` into one Fourier coefficient of the ring; inverse FFT (a private FFT of the crate, for lengths that are not a power of two a chirp method over a padded power of two, `4 nextpow2(2n - 1)` scratch) gives the longitude samples with `2 pi j / n` spacing. Work: O(rings^2 + rings top^2 + rings n log n) with the ring table. Range: `top+1` (Gauss-Legendre) or `2(top+1)` (equiangular) rings; at least `2 top + 1` longitudes. Errors: `InvalidInput`/`Length` names `coefficients`, `top`, `grid`, `map` or `scratch`; `map` is unchanged on an error. Uncertainty form `synthesis_u`: the sum is linear in the parts, so the variance of a sample is the sum over orders of the squared kernels times the variances; the kernels are squared ring by ring in O(top^3) work, with doubled frequencies for the Fourier squares; the values have the bits of `synthesis`. Source: Driscoll and Healy 1994 and Schaeffer 2013 are named but were not read; open gap.

## analysis

What it calculates: the coefficients `a_lm = sum_i w_i P(l, m, x_i) F_m(i)`, where `F_m(i)` is the Fourier coefficient of order `m` of ring `i` divided by `n`, and `w_i` are the weights of `ring_weights`. Steps: forward FFT of each ring; weighted Legendre sums per order and degree with the same columns as `synthesis`; the imaginary part at order 0 is set to zero. Work and scratch as `synthesis`. Range: Gauss-Legendre at least `top+1` rings, equiangular at least `2(top+1)`, at least `2 top + 1` longitudes. Errors: `InvalidInput`/`Length` names `map`, `top`, `grid`, `coefficients` or `scratch`; `coefficients` are unchanged on an error. Uncertainty form `analysis_u`: linear in the map, so exact variances from the squared kernels, in O(top^3) work. Source: as `synthesis`; open gap.
