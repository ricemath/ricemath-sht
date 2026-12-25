# Vector harmonics and gradient (Rust)

Source: derived from the definition of the Laplace-Beltrami operator and the spin raising operator (`read: none`, `locator: missing`). No constant from memory.

## New signatures (all generic over `T: Float`, return `Result<_, Error>` unless noted)

- `vector_work_len(top: usize, n_side: usize) -> usize` (const)
- `vector_synthesis(gradient: &[Complex<T>], curl: &[Complex<T>], top, radius: T, n_side, north: &mut [T], east: &mut [T], buffers: VectorBuffers<'_, T>)`
- `gradient_field(coefficients: &[Complex<T>], top, radius, n_side, north, east, buffers)`
- `vector_analysis(wind: Wind<'_, T>, n_side, top, radius, iterations, gradient: &mut [Complex<T>], curl: &mut [Complex<T>], buffers)`
- `divergence(wind, n_side, top, radius, iterations, out: &mut [Complex<T>], buffers)`
- `vertical_curl(wind, n_side, top, radius, iterations, out, buffers)`
- `laplacian(coefficients: &mut [Complex<T>], top, radius)`
- `inverse_laplacian(coefficients, top, radius)` (degree 0 set to zero)
- `gaussian_smooth(coefficients, top, radius, sigma: T)`
- `laplacian_u`, `inverse_laplacian_u`: `(coefficients, std_dev: &[T], top, radius, uncertainty: &mut [ComplexVariance<T>])`
- `gaussian_smooth_u(coefficients, std_dev, top, radius, sigma, uncertainty)`
- Types: `VectorBuffers { work, scratch }`, `Wind { north, east }`.

Sign: the spin-1 field `v_n - i v_e` has coefficients `sqrt(l(l+1)) (S_lm + i T_lm) / R`; `v = grad S + r x grad T`.

## Measured accuracy (tests/vector.rs)

Oracle closed forms: f64 within 1e-9, f32 within the type tolerance. Synthesis then analysis: 1e-4 of the largest coefficient. Curl of a gradient and divergence of a curl: below 1e-4 of the field scale. Laplacian eigenvalue: 1e-14 relative. Solid-body vertical curl: matches `2 omega cos(theta)`.

## Left out

- `_u` forms of the map-based functions (synthesis, analysis, divergence, curl, gradient): the refinement loop has no cheap first-order rule.
- Other languages (`capi/` etc.): later tasks.

## Languages now

Rust, Go (`go/`) and Ada (`ada/`, package `Vector`, native ports, tested with the same reference files) have these functions. C, C#, Java and Python have them through the C library. Other bindings may have them too: see the binding's own page. WebAssembly (`wasm/`) and the Excel add-in (`excel/`) have them too.
