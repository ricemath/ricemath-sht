# Methods: quadrature

## gauss_legendre_rings

What it calculates: the `n` cosines `z_i` (roots of the Legendre polynomial `P_n`) and the weights `w_i` of the Gauss-Legendre rule, from the north pole to the south pole. `sum w_i p(z_i)` is the integral of `p` over [-1, 1] for each polynomial of degree below `2n`; the weights sum to 2.

Steps the code does: (1) check that the buffers have the same length, from 1 to 65535. (2) For each root in the positive half, start from an estimate and run Newton's method on `P_n`, with `P_n` and its derivative from the upward recurrence in `f64`. (3) The weight of a root is `2 / ((1 - z^2) P_n'(z)^2)`. (4) The negative half is the mirror, so both halves have the same bits. Work is of order `n^2`. Errors: `Length` for a wrong length. Source: no source is named in the code; the entry is an open gap.
