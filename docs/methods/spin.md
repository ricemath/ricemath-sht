# Methods: spin

The spin-weighted function is `(-1)^s sqrt((2l+1)/(4 pi)) d^l_(m,-s)(theta) e^(i m phi)` with `s` from -2 to 2. The grid has `4 n_side - 1` rings and `12 n_side^2` pixels of equal area; a map holds the pixels ring by ring from the north. Complex coefficients have order `m` from `-top` to `top` and degree `l` from `|m|`.

## spin_value

What it calculates: the function above without the factor `e^(i m phi)`, for one degree. Steps: a three-term recurrence in the degree, run on a scaled value, so that a start value below the range of `f64` is exact; it starts at degree `max(|m|, |s|)`; `spin_column` writes all degrees from there, and `spin_value` is its last item. Range: `spin` from -2 to 2, degree at most 4096; `theta` in radians, finite. Errors: `InvalidInput` names `spin`, `m`, `theta`, `out` or `degree`; `Length` names an empty `out`. Source: Goldberg et al. 1967 is named but was not read; open gap.

## equal_area_rings

What it calculates: for each of the `4 n_side - 1` rings, from the north: the cosine of the colatitude of its pixel centres, the number of pixels, and the first longitude in radians (three values per ring). Steps: with `n = n_side` and ring `i` from 1 to `4n - 1`, let `near = min(i, 4n - i)`. For `near < n` (polar cap) the cosine is `(3n^2 - near^2)/(3n^2)`, the count is `4 near` and the first longitude is `2 pi (1/2)/count`. Otherwise (belt) the cosine is `(4n - 2 near)/(3n)`, the count is `4n` and the shift is 1/2 when `(near + 1 - n)` is odd, else 0. The cosine has the sign minus for the southern rings. Every pixel has the same area. Range: `n_side` from 1 to 4096; `out` has `3 (4 n_side - 1)` items. Errors: `InvalidInput` names `n_side`; `Length` names `out`; `out` is unchanged on an error. Source: Gorski et al. 2005 is named but was not read; open gap.

## spin_scratch_len

The number of scratch items of the spin transforms: `5 top + 3`. A definition of a buffer size from the code.

## equal_area_pixels

The number of pixels of the grid: `12 n_side^2`. A definition (the count of pixels of the equal-area grid); `n_side` is from 1 to 4096, else `InvalidInput` names `n_side`.

## spin_coefficient_index

What it calculates: the position of degree `l` and order `m` (`-l <= m <= l`) in the array of `(top+1)^2` complex coefficients. Equation: `index = block(m) + l - |m|`, with `block(m) = top (top+1)/2 + m (top+1) - m (m-1)/2` for `m >= 0` and `block(m) = t (t+1)/2` with `t = top - |m|` for `m < 0`. Errors: `InvalidInput` names `top`, `l` or `m`. A definition of a layout.

## spin_synthesis

What it calculates: the pixels `f = sum over l, m of a_lm sY_lm` on the equal-area grid. Steps: for each ring, for each order `m`, sum the degrees with the column of `spin_column`; multiply by the phase `e^(i m phi)` at each pixel (the phase is taken modulo a full turn); add over the orders. Cost O(pixels top). Coefficients of a degree below `|spin|` are not used. Errors: `InvalidInput` names `spin`, `n_side`, `top` or `coefficients` (not finite); `Length` names `coefficients`, `map` or `scratch`; `map` is unchanged on an error. Uncertainty form `spin_synthesis_u`: linear, so the variance of a pixel is the sum of the squares of the real and imaginary part of each term, with the sums over the degrees first and then over the orders with the squared phase. No source is named; open gap.

## spin_analysis

What it calculates: `a_lm = w sum over pixels of f conj(sY_lm)` with the equal weight `w = 4 pi / (12 n_side^2)`. The weights are equal, so the sum is not an exact quadrature: the result for a band-limited map has an error (about 0.03 of the largest coefficient for `n_side = 8`, top degree 15, as the doc comment measures). Cost O(pixels top). Coefficients of a degree below `|spin|` are set to zero. Errors: as `spin_synthesis`, with `map` for a value that is not finite. Uncertainty form `spin_analysis_u`: linear in the map; the sums of the squared phase over the pixels of a ring and order are done once and weighted by the square of the function at the ring. No source is named; open gap.

## spin_analysis_refined

What it calculates: `a` starts as `spin_analysis` of the map; then `iterations` times, `delta = spin_analysis(map - spin_synthesis(a))` is added to `a`. The repeat makes the error of the equal-weight analysis smaller for a band-limited map. `residual` has the length of the map and `delta` the length of the coefficients, both from the caller (`RefineBuffers`). Errors: those of `spin_analysis`; `Length` names `residual` or `delta`. No source is named; open gap.
