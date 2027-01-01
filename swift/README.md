# ricemath-sht for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

This library does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also rotates coefficients, computes the power at each degree,
and carries the uncertainty of your samples through each step. The Swift package
`RiceMathSht` calls the ricemath-sht C library. It has no other dependency.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
The package is not in a Swift package index. Use it from the source, as below.

## Install

1. Build the C library with cargo, in the root of the repository:

   ```text
   cargo build --release -p ricemath-sht-capi
   ```

   This makes `target/release/libricemath_sht_capi.so`.

2. Add the `swift/` folder as a path dependency in the `Package.swift` of your program:

   ```swift
   dependencies: [.package(path: "path/to/ricemath-sht/swift")],
   targets: [.executableTarget(name: "App", dependencies: [
       .product(name: "RiceMathSht", package: "swift")])]
   ```

3. Tell the linker where the C library is, when you build and when you run:

   ```text
   swift build -Xlinker -L -Xlinker /path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release
   ```

## Example

```swift
import RiceMathSht

let index = try coefficientIndex(top: 2, l: 2, m: 1)
print("index=\(index)")
var power = [0.0]
try powerSpectrum(coefficients: [Complex(re: 1.0625, im: 0.0)], top: 0, out: &power)
print("power=\(power[0])")
```

Output:

```text
index=4
power=1.12890625
```

## Rules for all functions

- Angles are in radians. Cosines are dimensionless.
- A function that fills an array takes it as an `inout` argument. You give the array its length.
  The C library checks the length. A scratch or work array has its own length function,
  for example `gridScratchLen`.
- A function with one number as its result, such as a length or an index, returns an `Int`.
- A complex number is `Complex<Double>` or `Complex<Float>`. A variance is `ComplexVariance`.
  It has the variance of the real part, the variance of the imaginary part and the covariance.
- Coefficients of a real map use order first, then degree. Their count is `(top+1)*(top+2)/2`.
  Spin coefficients use signed orders. Their count is `(top+1)*(top+1)`.
- Each function has a `Double` form. Where it has a `Float` value or array, the `Float` form
  has the same name. Where it has none, the `Float` form has the name of the `Double` form
  and `F32` at the end.
- A function keeps no memory after it returns. It is safe to call from many threads.

## Errors

A rejected input throws a `ShtError`. It has a `kind` (`.invalid`, `.length`, `.overflow`,
`.nullBuffer` or `.internal`), an `argument` that names the argument, and a `reason`.
The process goes on. The library never gives a status number.

```swift
do {
    var map = [Double](repeating: 0, count: 10)
    var scratch = [Double](repeating: 0, count: 100)
    let grid = Grid(family: .gaussLegendre, count: 2, longitudes: 5)
    let coefficients = [Complex<Double>](repeating: Complex(re: 0, im: 0), count: 2)
    try synthesis(coefficients: coefficients, top: 1, grid: grid, map: &map, scratch: &scratch)
} catch let error as ShtError {
    print(error.kind, error.argument, error.reason)
}
```

Output:

```text
length coefficients wrong buffer length
```

## Results with a standard deviation

A function with `U` at the end of its name (for example `synthesisU`) takes a `stdDev` array.
Give one value for all samples, or one value for each part of each sample.
It gives the result and its uncertainty in separate arrays. Zero deviations give zero
uncertainty, and the values are the same as for the plain function.
`polar` gives a `PolarResult` with an amplitude, a phase and the standard deviation of each.
It throws `.invalid` when a value is zero within its uncertainty, because it has no phase then.
`powerSpectrumU` also gives `noiseBias`, an exact additive bias of the noise.

## Functions

Each line has the C name, the Swift call with its argument labels, the inputs with their units,
and the result with its unit. The `Float` form shares the line of the `Double` form.
Each call is a function of the module `RiceMathSht`. Each call throws `ShtError`.

<!-- functions:start -->
| C name | Swift call | Inputs | Result |
| --- | --- | --- | --- |
| `gauss_legendre_rings(cosines, weights)` | `gaussLegendreRings(cosines:weights:)` | `cosines`: an output slice with one item for each ring, 1 to 65535 items. `weights`: an output slice with the same length. Both can be `f32` or `f64`. | The cosines of the colatitudes, from the north pole to the south pole, and the weight of each ring. The weights add up to 2. It has a `Float` form. |
| `legendre_column(m, cosine, out)` | `legendreColumn(m:cosine:out:)` | `m`: the order, at most 16384. `cosine`: the cosine of the colatitude, finite and in [-1, 1]. `out`: an output slice, not empty. It must not reach a degree above 16384. | `out[i]` is the value for degree `m + i`, with unit norm and the Condon–Shortley sign. It has a `Float` form. |
| `legendre_value(m, degree, x, out)` | `legendreValue(m:degree:x:out:)` | `m`: the order, at most 16384. `degree`: from `m` to 16384. `x`: the cosine of the colatitude, finite and in [-1, 1]. | The orthonormal associated Legendre function of order `m` and degree `degree` at `x`. It has a `Float` form. |
| `ring_weights(rings, cosines, weights)` | `ringWeights(rings:cosines:weights:)` | `rings`: a `Rings` value with the ring count, 1 to 65535 (at least 2 for Clenshaw–Curtis). `cosines` and `weights`: output slices, each with exactly that many items. | The cosines of the colatitudes, from north to south, and the weights. The weights add up to 2. It has a `Float` form. |
| `coefficient_index(top, l, m, out)` | `coefficientIndex(top:l:m:)` | `top`: the top degree, at most `MAX_DEGREE`. `l`: the degree, at most `top`. `m`: the order, at most `l`. | The index in the array. The array holds `(top+1)*(top+2)/2` items. Order zero comes first (degrees 0 to `top`), then order 1, and so on. The `Float` form is `coefficientIndexF32`. |
| `synthesis_at(coefficients, top, longitude, cosine, out)` | `synthesisAt(coefficients:top:longitude:cosine:out:)` | `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree. `longitude`: finite, in radians. `cosine`: the cosine of the colatitude, finite and in [-1, 1]. | The real value `a_l0 Y_l0 + 2 Re(a_lm Y_lm)`, summed over all degrees and the positive orders. It has a `Float` form. |
| `synthesis(coefficients, top, grid, map, scratch)` | `synthesis(coefficients:top:grid:map:scratch:)` | `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree, at most `MAX_DEGREE`. `grid`: a `Grid`. `map`: an output slice with `rings * longitudes` items. `scratch`: at least [`scratch_len`](#scratch_len) items. | The real map, ring by ring from the north. Ring sample `j` has the longitude `2 pi j / longitudes`. It has a `Float` form. |
| `analysis(map, grid, top, coefficients, scratch)` | `analysis(map:grid:top:coefficients:scratch:)` | `map`: `rings * longitudes` finite values, ring by ring from the north. `grid`: a `Grid`. `top`: the top degree, at most `MAX_DEGREE`. `coefficients`: an output slice with `(top+1)*(top+2)/2` items. `scratch`: at least [`scratch_len`](#scratch_len) items. | The complex coefficients for orders `m >= 0` in the order of [`coefficient_index`](#coefficient_index). It has a `Float` form. |
| `synthesis_u(coefficients, stdDev, top, grid, map, uncertainty, scratch)` | `synthesisU(coefficients:stdDev:top:grid:map:uncertainty:scratch:)` | The inputs of [`synthesis`](#synthesis), and `std_dev`: one non-negative value for all parts, or `2 * (top+1)*(top+2)/2` values that give the real and the imaginary part of each coefficient in turn. `uncertainty`: an output slice with the length of the map. | The map, with the same bits as [`synthesis`](#synthesis), and the standard uncertainty of each map value. It has a `Float` form. |
| `analysis_u(map, stdDev, grid, top, coefficients, variance, scratch)` | `analysisU(map:stdDev:grid:top:coefficients:variance:scratch:)` | The inputs of [`analysis`](#analysis), and `std_dev`: one non-negative value for all samples, or one value for each map sample. `variance`: an output slice of `ComplexVariance` with `(top+1)*(top+2)/2` items. | The coefficients, with the same bits as [`analysis`](#analysis), and for each one the variance of the real part, the variance of the imaginary part and their covariance. It has a `Float` form. |
| `wigner_d(l, beta, out)` | `wignerD(l:beta:out:)` | `l`: the degree, at most 1024. `beta`: the tilt angle in radians, finite. `out`: an output slice with exactly `(2*l+1)^2` items. | The matrix `d^l_ab(beta)` in row order, with both orders `a` and `b` from `-l` to `l`. Each row has unit norm. It has a `Float` form. |
| `rotate(coefficients, top, alpha, beta, gamma, scratch)` | `rotate(coefficients:top:alpha:beta:gamma:scratch:)` | `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items, changed in place. `top`: the top degree, at most 1024. `alpha`, `beta`, `gamma`: the three angles in radians, each finite. `scratch`: at least `(2*top+1)^2 + 2*(top+1)` real items. | The coefficients of the rotated map, written over the input. It has a `Float` form. |
| `rotate_u(coefficients, stdDev, top, alpha, beta, gamma, uncertainty, scratch)` | `rotateU(coefficients:stdDev:top:alpha:beta:gamma:uncertainty:scratch:)` | The inputs of [`rotate`](#rotate), and `std_dev`: one non-negative value, or interleaved real and imaginary values for all coefficients. `uncertainty`: an output slice of `ComplexVariance` with one item for each coefficient. | The rotated coefficients, with the same bits as [`rotate`](#rotate), and for each the variance of its real part, the variance of its imaginary part and the covariance. It has a `Float` form. |
| `power_spectrum(coefficients, top, out)` | `powerSpectrum(coefficients:top:out:)` | `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree. `out`: an output slice with `top+1` items. | `out[l]` is `C_l = (\|a_l0\|^2 + 2 sum over m>0 of \|a_lm\|^2) / (2*l+1)`, the mean squared coefficient of degree `l`. It has a `Float` form. |
| `power_spectrum_u(coefficients, stdDev, top, out, uncertainty, noiseBias)` | `powerSpectrumU(coefficients:stdDev:top:out:uncertainty:noiseBias:)` | The inputs of [`power_spectrum`](#power_spectrum), and `std_dev`: one non-negative value, or interleaved real and imaginary values for all coefficients. `uncertainty` and `noise_bias`: output slices with `top+1` items each. | The power, its standard uncertainty by the first derivative, and the noise bias, for each degree. It has a `Float` form. |
| `spin_column(spin, m, theta, out)` | `spinColumn(spin:m:theta:out:)` | `spin`: from -2 to 2. `m`: the order, with `\|m\|` at most 4096. `theta`: the colatitude in radians, finite. `out`: an output slice, not empty, that does not reach a degree above 4096. | `out[i]` is the value for the degree `max(\|m\|, \|spin\|) + i`, without the factor `e^(i m phi)`. It has a `Float` form. |
| `spin_value(spin, m, degree, theta, out)` | `spinValue(spin:m:degree:theta:out:)` | `spin`: from -2 to 2. `m`: the order, as an integer, with `\|m\|` at most 4096. `degree`: from `max(\|m\|, \|spin\|)` to 4096. `theta`: the colatitude in radians, finite. | The value without the factor `e^(i m phi)`. It has a `Float` form. |
| `equal_area_rings(nSide, out)` | `equalAreaRings(nSide:out:)` | `n_side`: from 1 to 4096. `out`: an output slice with `3 * (4*n_side - 1)` items. | Three values for each ring, from the north: the cosine of the colatitude of its pixel centres, the number of pixels, and the first longitude in radians. It has a `Float` form. |
| `spin_scratch_len(top, out)` | `spinScratchLen(top:)` | `top`: the top degree. | `5 * top + 3`. The `Float` form is `spinScratchLenF32`. |
| `equal_area_pixels(nSide, out)` | `equalAreaPixels(nSide:)` | `n_side`: from 1 to 4096. | `12 * n_side^2`. The `Float` form is `equalAreaPixelsF32`. |
| `spin_coefficient_index(top, l, m, out)` | `spinCoefficientIndex(top:l:m:)` | `top`: the top degree, at most 4096. `l`: the degree, at most `top`. `m`: the order, from `-l` to `l`. | The index in an array of `(top+1)^2` items. Orders run from `-top` to `top`, and the degrees rise inside each order. The `Float` form is `spinCoefficientIndexF32`. |
| `spin_synthesis(spin, coefficients, top, nSide, map, scratch)` | `spinSynthesis(spin:coefficients:top:nSide:map:scratch:)` | `spin`: from -2 to 2. `coefficients`: `(top+1)^2` finite complex numbers. `top`: the top degree, at most 4096. `n_side`: from 1 to 4096. `map`: an output slice of `12*n_side^2` complex items. `scratch`: at least `5*top+3` items. | The complex map, ring by ring from the north, each ring from its first longitude eastward. It has a `Float` form. |
| `spin_analysis(spin, map, nSide, top, coefficients, scratch)` | `spinAnalysis(spin:map:nSide:top:coefficients:scratch:)` | `spin`: from -2 to 2. `map`: `12*n_side^2` complex values. `n_side`: from 1 to 4096. `top`: the top degree, at most 4096. `coefficients`: an output slice with `(top+1)^2` items. `scratch`: at least `5*top+3` items. | The complex coefficients. Coefficients of a degree below `\|spin\|` are set to zero. It has a `Float` form. |
| `spin_analysis_refined(spin, map, nSide, top, iterations, coefficients, residual, delta, scratch)` | `spinAnalysisRefined(spin:map:nSide:top:iterations:coefficients:residual:delta:scratch:)` | The inputs of [`spin_analysis`](#spin_analysis) and `iterations`: the number of repeats. `buffers`: a `RefineBuffers` value with `residual` (the length of the map), `delta` (the length of the coefficients) and `scratch` (`5*top+3` items). | The coefficients after the repeats. It has a `Float` form. |
| `spin_synthesis_u(spin, coefficients, stdDev, top, nSide, map, variance, scratch)` | `spinSynthesisU(spin:coefficients:stdDev:top:nSide:map:variance:scratch:)` | The inputs of [`spin_synthesis`](#spin_synthesis), and `std_dev`: one non-negative value, or `2 * (top+1)^2` values (real and imaginary for each coefficient in turn). `variance`: an output slice of `ComplexVariance` with the length of the map. | The map with the same bits as [`spin_synthesis`](#spin_synthesis), and for each pixel the variance of the real part, of the imaginary part and their covariance. It has a `Float` form. |
| `spin_analysis_u(spin, map, stdDev, nSide, top, coefficients, variance, scratch)` | `spinAnalysisU(spin:map:stdDev:nSide:top:coefficients:variance:scratch:)` | The inputs of [`spin_analysis`](#spin_analysis), and `std_dev`: one non-negative value, or `2 * 12 * n_side^2` values (real and imaginary for each pixel in turn). `variance`: an output slice of `ComplexVariance` with the length of the coefficients. | The coefficients with the same bits as [`spin_analysis`](#spin_analysis), and for each one the variance of the real part, of the imaginary part and their covariance. It has a `Float` form. |
| `polar(value, variance, out)` | `polar(value:variance:out:)` | `value`: a finite `Complex`. `variance`: a `ComplexVariance` with finite values and non-negative variances. | A `Polar` value: the amplitude, its standard uncertainty, the phase in radians from `-pi` to `pi`, and its standard uncertainty in radians. It has a `Float` form. |
| `grid_scratch_len(grid, top, out)` | `gridScratchLen(grid:top:)` | none | see the C page The `Float` form is `gridScratchLenF32`. |
| `vector_work_len(top, nSide, out)` | `vectorWorkLen(top:nSide:)` | `top`, `n_side`. | `2 * (12 n_side^2 + (top+1)^2)`. The `Float` form is `vectorWorkLenF32`. |
| `vector_synthesis(gradient, curl, top, radius, nSide, north, east, work, scratch)` | `vectorSynthesis(gradient:curl:top:radius:nSide:north:east:work:scratch:)` | `gradient`, `curl`: coefficients of `S` and `T` ((top+1)(top+2)/2 items); `top` (at most 4096); `radius` (finite, above 0); `n_side` (1 to 4096); `north`, `east`: maps of `12 n_side^2` items; `buffers`. | The maps, in the unit of the field. Sign: spin-1 field `v_n - i v_e` has coefficients `sqrt(l(l+1)) (S + iT) / R`. It has a `Float` form. |
| `gradient_field(coefficients, top, radius, nSide, north, east, work, scratch)` | `gradientField(coefficients:top:radius:nSide:north:east:work:scratch:)` | `coefficients`, `top`, `radius`, `n_side`, `north`, `east`, `buffers`. | see the C page It has a `Float` form. |
| `vector_analysis(north, east, nSide, top, radius, iterations, gradient, curl, work, scratch)` | `vectorAnalysis(north:east:nSide:top:radius:iterations:gradient:curl:work:scratch:)` | `wind: Wind { north, east }`, `n_side`, `top`, `radius`, `iterations` (refinement passes), `gradient`, `curl` (outputs), `buffers`. | see the C page It has a `Float` form. |
| `divergence(north, east, nSide, top, radius, iterations, out, work, scratch)` | `divergence(north:east:nSide:top:radius:iterations:out:work:scratch:)` | as `vector_analysis` with one output `out`. | see the C page It has a `Float` form. |
| `vertical_curl(north, east, nSide, top, radius, iterations, out, work, scratch)` | `verticalCurl(north:east:nSide:top:radius:iterations:out:work:scratch:)` | as `divergence`. | see the C page It has a `Float` form. |
| `laplacian(coefficients, top, radius)` | `laplacian(coefficients:top:radius:)` | `coefficients`, `top`, `radius` (finite, above 0). | see the C page It has a `Float` form. |
| `inverse_laplacian(coefficients, top, radius)` | `inverseLaplacian(coefficients:top:radius:)` | none | see the C page It has a `Float` form. |
| `gaussian_smooth(coefficients, top, radius, sigma)` | `gaussianSmooth(coefficients:top:radius:sigma:)` | `coefficients`, `top`, `radius`, `sigma` (finite, 0 or more). | see the C page It has a `Float` form. |
| `laplacian_u(coefficients, stdDev, top, radius, uncertainty)` | `laplacianU(coefficients:stdDev:top:radius:uncertainty:)` | none | see the C page It has a `Float` form. |
| `inverse_laplacian_u(coefficients, stdDev, top, radius, uncertainty)` | `inverseLaplacianU(coefficients:stdDev:top:radius:uncertainty:)` | none | see the C page It has a `Float` form. |
| `gaussian_smooth_u(coefficients, stdDev, top, radius, sigma, uncertainty)` | `gaussianSmoothU(coefficients:stdDev:top:radius:sigma:uncertainty:)` | none | see the C page It has a `Float` form. |
| `wigner_3j(j1, j2, j3, m1, m2, m3, out)` | `wigner3j(j1:j2:j3:m1:m2:m3:out:)` | `j1`, `j2` at most 1023, `j3` at most 2046, and the orders `m1`, `m2`, `m3` with `\|m\| <= j` for each column. | The symbol in `f32` or `f64`. It is 0 when `m1 + m2 + m3` is not 0 or `j3` is outside `\|j1 - j2\| ..= j1 + j2`. It has a `Float` form. |
| `wigner_3j_range(j1, j2, m1, m2, out)` | `wigner3jRange(j1:j2:m1:m2:)` | `j1`, `j2` (at most 1023), `m1`, `m2` (`\|m\| <= j`). | `(j3_min, count)`. The `Float` form is `wigner3jRangeF32`. |
| `wigner_3j_all(j1, j2, m1, m2, out, first)` | `wigner3jAll(j1:j2:m1:m2:out:first:)` | `j1`, `j2`, `m1`, `m2` as above. `out`: a slice with exactly `count` items. | `out[i]` is `(j1 j2 j3; m1 m2 -m1-m2)` for `j3 = j3_min + i`. The call returns `j3_min`. It has a `Float` form. |
| `clebsch_gordan(j1, m1, j2, m2, j, m, out)` | `clebschGordan(j1:m1:j2:m2:j:m:out:)` | `j1`, `j2` at most 1023, `j` at most 2046, and orders with `\|m\| <= j` for each state. | `(-1)^(j1 - j2 + m) sqrt(2j + 1) (j1 j2 j; m1 m2 -m)`, with the sign rule of Condon and Shortley. It is 0 when `m1 + m2 != m` or the triangle rule fails. It has a `Float` form. |
| `gaunt(l1, l2, l3, m1, m2, m3, out)` | `gaunt(l1:l2:l3:m1:m2:m3:out:)` | `l1`, `l2` at most 1023, `l3` at most 2046, orders with `\|m\| <= l`. | The integral of `Y(l1,m1) Y(l2,m2) Y(l3,m3)`, with no conjugate. It is 0 when the orders do not sum to 0, the triangle rule fails or `l1 + l2 + l3` is odd. It has a `Float` form. |
| `mask_coupling(w, top, out)` | `maskCoupling(w:top:out:)` | `w`: the mask spectrum `W(l)`, finite, not negative, at least one value; give it up to degree `2 * top` (missing degrees count as 0). `top`: the largest degree, at most 1023. `out`: `(top + 1)^2` values. | `out[l1 * (top + 1) + l2]` is `M(l1, l2)`, without a unit. A mask equal to 1 gives the unit matrix. It has a `Float` form. |
| `bin_matrix(m, top, edges, out)` | `binMatrix(m:top:edges:out:)` | `m`: the matrix of `mask_coupling`. `top`. `edges`: rising bin edges; bin `b` holds the degrees `edges[b] .. edges[b + 1]`, and the last edge is at most `top + 1`. `out`: `(edges.len() - 1)^2` values. | `K(b, c)`, the mean over the degrees of bin `b` of the sum of `M(l1, l2)` over the degrees of bin `c`. The true spectrum is taken as constant inside a bin. It has a `Float` form. |
| `bin_spectrum(c, edges, out)` | `binSpectrum(c:edges:out:)` | `c`: a spectrum. `edges` as above, with a last edge at most `c.len()`. `out`: one value for each bin. | the mean of `c[l]` in each bin, in the unit of `c`. It has a `Float` form. |
| `decouple_work_len(n, out)` | `decoupleWorkLen(n:)` | none | see the C page The `Float` form is `decoupleWorkLenF32`. |
| `decouple(k, n, c, work, out)` | `decouple(k:n:c:work:out:)` | `k`: the binned matrix (`n` by `n`). `n`. `c`: the binned spectrum of the masked field (`n` values). `work`: `decouple_work_len(n)` values of `f64`. `out`: `n` values. | `x` with `K x = c`, in the unit of `c`. The solve uses `f64`. It has a `Float` form. |
| `decouple_u(k, n, c, stdDev, work, out, uncertainty)` | `decoupleU(k:n:c:stdDev:work:out:uncertainty:)` | As `decouple`, plus `std_dev`: one standard uncertainty for each `c` value (finite, not negative, independent), and `uncertainty`: `n` values. | The values of `decouple` (same bits) and `u(x_i)^2 = sum over j of (K^-1)_ij^2 u(c_j)^2`. The rule is exact for this linear solve. `K` is taken as exact, and cosmic variance is not included. It has a `Float` form. |
| `apodised_cap(theta, radius, width, out)` | `apodisedCap(theta:radius:width:out:)` | `theta` in `[0, pi]`, `radius` in `(0, pi]`, `width` in `[0, radius]`, all in radians. The cap is centred on the pole. | 1 for `theta <= radius - width`, 0 for `theta >= radius`, and `(1 + cos(pi (theta - radius + width) / width)) / 2` between. No unit. It has a `Float` form. |
| `apodised_cap_work_len(top, out)` | `apodisedCapWorkLen(top:)` | none | see the C page The `Float` form is `apodisedCapWorkLenF32`. |
| `apodised_cap_spectrum(radius, width, top, work, out)` | `apodisedCapSpectrum(radius:width:top:work:out:)` | `radius`, `width` as above. `top`: at most 2046 (use `2 * top` of the data). `work`: `apodised_cap_work_len(top)` values of `f64`. `out`: `top + 1` values. | `W(l)` for `l = 0 ..= top`, from Gauss-Legendre quadrature in `theta` on the two smooth pieces of the mask (`2 top + 32` nodes each). It has a `Float` form. |
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: `bin_spectrum_u`. The measured Rust form has its own binding task.
