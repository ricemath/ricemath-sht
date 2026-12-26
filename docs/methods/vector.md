# Methods: vector

The calculus of the sphere of radius `R`. A tangent field `v` with north and east parts is `v = grad S + r x grad T`, `r` the outward unit vector; `S` and `T` are real scalar fields with coefficients in the layout of `coefficient_index`. The spin-1 field `v_n - i v_e` has the coefficients `sqrt(l (l+1)) (S_lm + i T_lm)/R`. Degree 0 has no vector part: it is ignored and written as zero. Identities used: `div grad S = laplacian S`, `div (r x grad T) = 0`, `r . curl grad S = 0`, `r . curl (r x grad T) = laplacian T`, `laplacian Y_lm = -l (l+1)/R^2 Y_lm`. They are stated in the module doc and are not derived here.

## vector_work_len

The number of complex work items of the vector functions: `2 (12 n_side^2 + (top+1)^2)`. A definition of a buffer size from the code.

## VectorBuffers::new

Groups the two caller buffers (`work` of `vector_work_len` complex items, `scratch` of `spin_scratch_len(top)` items) in one value. The values are moved into two fields; no check is done here, the functions that take it check the lengths. A definition of a helper.

## Wind::new

Groups the north and the east component slices (`12 n_side^2` items each) in one value. No check is done here. A definition of a helper.

## vector_synthesis

What it calculates: the north and east components on the equal-area grid from the coefficients of `S` (`gradient`) and `T` (`curl`) on a sphere of radius `radius`. Steps: for each degree `l >= 1` and order `m >= 0` write `k (S_lm + i T_lm)` at order `m` and `(-1)^m k (conj S_lm + i conj T_lm)` at order `-m` of the spin-1 coefficients, with `k = SIGN sqrt(l (l+1))/R` (`SIGN` links the spin-1 function of the crate to the raising operator); run `spin_synthesis` with spin 1 into the complex work buffer, and take the real part as north and the minus imaginary part as east (the sign is the one of the code). Units: the field unit `U`; the potentials have unit `U` times the unit of `radius`. `gradient_field` is the case of a zero curl. Range and errors: `InvalidInput` names `top`, `n_side`, `radius` (not finite or not positive), `gradient` or `curl` (not finite, or an imaginary part at order 0); `Length` names the buffers; the outputs are unchanged on an error. No source was read; open gap.

## vector_analysis

What it calculates: the coefficients of `S` and `T` from `north`, `east`: the inverse of `vector_synthesis`. Steps: `spin_analysis_refined` of the spin-1 field with `iterations` repeats (3 is a good value), then for each `l >= 1` and `m >= 0` recover `S_lm` from `(a + (-1)^m conj b)/2` and `i T_lm` from `(a - (-1)^m conj b)/2` (`a`, `b` the coefficients of orders `m` and `-m`), multiply by `SIGN R/sqrt(l (l+1))`; degree 0 is written as zero. Errors: those of `vector_synthesis`, plus `north`/`east` not finite; the coefficients are unchanged on an error. No source was read; open gap.

## divergence

The divergence of `v = grad S + r x grad T` is `laplacian S`, so each coefficient of degree `l` is `-l (l+1)/R^2` times that of `S`, found by the analysis of `vector_analysis` (the same arguments; `out` has `(top+1)(top+2)/2` items). Unit: the unit of the field per unit of `radius`. No source was read; the identity is not derived; open gap.

## vertical_curl

The vertical curl (the component along the outward normal) is `laplacian T`, so each coefficient of degree `l` is `-l (l+1)/R^2` times that of `T`, found by the analysis of `vector_analysis`. Unit: the unit of the field per unit of `radius`. A solid-body rotation with rate `w` has the east wind `w R sin(theta)` and the vertical curl `2 w cos(theta)`. No source was read; the identity is not derived; open gap.

## laplacian

Derivation. Start: the spherical harmonics satisfy `laplacian Y_lm = -l (l+1)/R^2 Y_lm` on a sphere of radius `R`, and the Laplacian is linear. For `f = sum a_lm Y_lm` the result is `sum (-l (l+1)/R^2) a_lm Y_lm`, so the coefficient of degree `l` is multiplied by `-l (l+1)/R^2`. Steps the code does: check `radius`, `top` and the coefficients, then multiply each stored coefficient in place. Unit: the unit of the field per square unit of `radius`. Errors: `InvalidInput` names `top`, `radius` (not finite or not positive) or `coefficients` (not finite, or an imaginary part at order 0); `coefficients` are unchanged on an error. Uncertainty form `laplacian_u`: the operator is linear and diagonal, so the standard deviation of each part is multiplied by the absolute value of the factor of its degree; the parts are independent, so the covariance is 0; the values have the bits of `laplacian`.

## inverse_laplacian

Derivation. From the equation of `laplacian`, solving `laplacian f = g` gives the factor `-R^2/(l (l+1))` for each degree `l >= 1`. The Laplacian maps a constant to zero, so degree 0 has no inverse: the code sets degree 0 to zero (the solution of zero mean) and reports no error. Errors as `laplacian`. Uncertainty form `inverse_laplacian_u`: as `laplacian_u` with the absolute factor; the variance of degree 0 is 0.

## gaussian_smooth

Derivation. Start: the heat equation `d f/dt = laplacian f` has the solution `f(t) = exp(t laplacian) f(0)`. On the harmonics `exp(t laplacian)` multiplies the degree `l` by `exp(-t l (l+1)/R^2)`. With `t = sigma^2/2` the factor is `exp(-l (l+1) sigma^2/(2 R^2))`. For `sigma` much smaller than `radius` this is a Gaussian of standard deviation `sigma` over the surface; `sigma = 0` changes nothing. Steps: check the arguments, multiply each coefficient. Errors: those of `laplacian`, and `InvalidInput` names `sigma` (not finite or negative). Uncertainty form `gaussian_smooth_u`: as `laplacian_u`.
