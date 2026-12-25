# Methods: uncertainty

## polar

What it calculates: amplitude `r = |z|`, phase `phi = atan2(y, x)` and their standard uncertainties, for `z = x + i y` with variances `vx`, `vy` and covariance `c` (units: the square of the unit of `z`; the phase is in radians).

Derivation from stated starting equations. Start: `r = sqrt(x^2 + y^2)`, `phi = atan2(y, x)`, and the first-order rule `var(f) = g^T V g` with `g` the gradient of `f` and `V` the covariance matrix `[[vx, c], [c, vy]]`. With `cos = x/r` and `sin = y/r`: the gradient of `r` is `(cos, sin)`, so `var(r) = cos^2 vx + sin^2 vy + 2 cos sin c`. The gradient of `phi` is `(-sin/r, cos/r)`, so `var(phi) = (sin^2 vx + cos^2 vy - 2 cos sin c) / r^2`.

Steps the code does: check finiteness and `vx, vy >= 0`; compute the largest eigenvalue `(vx+vy)/2 + hypot((vx-vy)/2, c)` and refuse when `r^2` is not above it (the phase has no meaning); compute the two variances above, clip a negative rounding result to 0, and take square roots. Errors: `InvalidInput` names `value` or `variance`. The rule is of first order, so it is not exact for a value near zero.
