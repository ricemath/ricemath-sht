# ricemath-sht for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

This library does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also rotates coefficients, computes the power at each degree,
and carries the uncertainty of your samples through each step. The package
`com.ricemath.sht.kotlin` is a thin layer over the Java package `com.ricemath.sht`.
It adds named arguments and default values. It does no calculation. It makes no native call
of its own.

It is for the desktop and server JVM with Java 22 or later. It is not for Android.

## Install from the source

You need Java 22 or later, `kotlinc` and the C library `ricemath_sht_capi`.
Build the C library from the repository:

```sh
cargo build --offline --release -p ricemath-sht-capi
```

Compile the Java classes, then the Kotlin package. `kotlin-stdlib.jar` is in the `lib` folder
of your Kotlin compiler:

```sh
javac --release 22 -d classes $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp classes -d classes \
  $(find kotlin/src/main/kotlin -name '*.kt') Example.kt
```

Run your program with native access allowed. Name the library file in a system property:

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.sht.lib=target/release/libricemath_sht_capi.so \
  -cp classes:kotlin-stdlib.jar ExampleKt
```

The library is found in the same order as for the Java package: the system property
`ricemath.sht.lib`, the environment variable `RICEMATH_SHT_LIB`, the system library path.

## Example

```kotlin
import com.ricemath.sht.kotlin.coefficientIndex
import com.ricemath.sht.kotlin.powerSpectrum

fun main() {
    println("index=" + coefficientIndex(top = 2, l = 2, m = 1))
    val power = powerSpectrum(coefficients = doubleArrayOf(1.0625, 0.0), top = 0)
    println("power=" + power[0])
}
```

Output:

```text
index=4
power=1.12890625
```

## Rules for all functions

- Angles are in radians. Cosines are dimensionless.
- A complex array holds the real part, then the imaginary part, for each number.
- A variance array holds the variance of the real part, the variance of the imaginary
  part and the covariance, for each number.
- Coefficients of a real map use order first, then degree. Their count is `(top+1)*(top+2)/2`.
- Spin coefficients use signed orders. Their count is `(top+1)*(top+1)`.
- Each function has a `Double` form. Where it has a `Float` argument or array, the `Float`
  form has the same name. Where it has none, the `Float` form has the name of the `Double`
  form and `F32` at the end.
- Arguments have names. Call `rotate(coefficients = c, top = 2, alpha = 0.1, beta = 0.2, gamma = 0.3)`.
  The argument `radius` has the default 1.0, the unit sphere.
- A function keeps no memory after it returns. It is safe to call from many threads.

## Errors

A rejected input throws `ShtException`. It is an unchecked exception.
`kind` gives an `ErrorKind`: `INVALID`, `LENGTH`, `OVERFLOW`, `NULL_BUFFER` or `INTERNAL`.
`argument` names the argument. `reason` gives the reason. The process goes on.

```kotlin
try {
    synthesis(DoubleArray(2), 1, Grid(Grid.Family.GAUSS_LEGENDRE, 2, 5))
} catch (e: ShtException) {
    println("${e.kind()} ${e.argument()} ${e.reason()}")
}
```

Output:

```text
LENGTH coefficients length 1, expected 3
```

## Results with a standard deviation

A function with `U` at the end of its name takes the argument `stdDev`. Give one value for all
samples, or one value for each part of each sample. It returns `Uncertain`: `value` is the
result, as the plain function gives it, and `uncertainty` is its standard uncertainty. For
complex results, `uncertainty` holds the variance of the real part, the variance of the
imaginary part and the covariance. `powerSpectrumU` returns `PowerSpectrum` with the fields
`power`, `uncertainty` and `noiseBias`. `polar` returns `PolarResult` with the fields
`amplitude`, `amplitudeStdDev`, `phase` and `phaseStdDev`. The `Float` forms give the same
fields with `Float` values.

```kotlin
val result = synthesisU(coefficients, stdDev = doubleArrayOf(0.1), top = 1, grid = grid)
println(result.value()[0].toString() + " +/- " + result.uncertainty()[0])
```

## Functions

The package has the functions of the file `Sht.kt` in the package `com.ricemath.sht.kotlin`.
It uses the Java classes `Grid` (ring family, ring count and longitudes), `ShtException` and
`ErrorKind`, and the Java result records `Rings`, `Uncertain`, `PowerSpectrum`,
`PolarResult`, `Wind`, `VectorCoefficients` and `Wigner3jFamily` with a `32` form that has
`float` fields. Each line of the table has the `Float` and the uncertain forms of the function.
A function that the Java package does not have is in `kotlin/not-in-this-package.tsv`
and on the line "Not in this package" of the table.

<!-- functions:begin -->
| Function | What it does | Kotlin call | Inputs | Result |
| --- | --- | --- | --- | --- |
| `gauss_legendre_rings(count)` | It gives the rings of a grid that is best for adding up a function on a sphere. For each ring it gives the cosine of the colatitude and a weight. You need it when you want the grid of a Gauss–Legendre transform. | `gaussLegendreRings(count: Int)`; float: `gaussLegendreRingsF32` | `count`: the number of items or rings | `Rings`. the cosines and the weights |
| `legendre_column(m, cosine, count)` | It gives the latitude part of the wave patterns of one order, for many degrees at once. You need it to build your own transform or to check a pattern. | `legendreColumn(m: Int, cosine: Double, count: Int)`; float: `legendreColumn` | `m`: the order; `cosine`: the cosine of the colatitude, dimensionless; `count`: the number of items or rings | `DoubleArray`. the dimensionless values |
| `legendre_value(m, degree, x)` | It gives one value of the latitude part of one wave pattern. You need it when you want one degree, not a whole column. | `legendreValue(m: Int, degree: Int, x: Double)`; float: `legendreValue` | `m`: the order; `degree`: the degree; `x`: the cosine argument, dimensionless | `Double`. the dimensionless value |
| `ring_weights(rings)` | It gives the rings and the weights for any of the four grid families. You need it when you want to see or reuse the rings that a transform uses. | `ringWeights(rings: Grid)`; float: `ringWeightsF32` | `rings`: the grid; its longitudes field is ignored | `Rings`. the cosines and the weights |
| `coefficient_index(top, l, m)` | It tells where the coefficient of one degree and one order sits in the coefficient array. You need it to read or write a single coefficient. | `coefficientIndex(top: Int, l: Int, m: Int)`; float: `coefficientIndexF32` | `top`: the top degree; `l`: the degree; `m`: the order | `Long`. the index |
| `grid_scratch_len(grid, top)` | It tells how many work slots a transform needs for a given grid and top degree. Call it before you make the scratch buffer. It is a method of `Grid`. | `gridScratchLen(grid: Grid, top: Int)`; float: `gridScratchLenF32` | `grid`: the ring grid; `top`: the top degree | `Long`. the number of real elements |
| `synthesis_at(coefficients, top, longitude, cosine)` | It gives the value of the map at one point on the sphere, from the coefficients. You need it for a single location. For a whole grid use `synthesis`. | `synthesisAt(coefficients: DoubleArray, top: Int, longitude: Double, cosine: Double)`; float: `synthesisAt` | `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree; `longitude`: the longitude in radians; `cosine`: the cosine of the colatitude, dimensionless | `Double`. the sample |
| `synthesis(coefficients, top, grid)` | It builds a map from coefficients on a ring grid. You need it to see the sky or the field that your coefficients describe. | `synthesis(coefficients: DoubleArray, top: Int, grid: Grid)`; float: `synthesis` | `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree; `grid`: the ring grid | `DoubleArray`. the map, in coefficient units |
| `analysis(map, grid, top)` | It finds the coefficients of a map that you measured on a ring grid. You need it to learn which wave patterns the map holds. | `analysis(map: DoubleArray, grid: Grid, top: Int)`; float: `analysis` | `map`: the map values; `grid`: the ring grid; `top`: the top degree | `DoubleArray`. the interleaved complex coefficients, in map units |
| `synthesis_u(coefficients, stdDev, top, grid)` | It builds the map like `synthesis` and also gives the uncertainty of each map value. You need it when your coefficients have known errors. | `synthesisU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, grid: Grid)`; float: `synthesisU` | `coefficients`: the complex coefficients as interleaved real and imaginary values; `stdDev`: one standard uncertainty for all values, or one for each value; `top`: the top degree; `grid`: the ring grid | `Uncertain`. the map and its standard uncertainties |
| `analysis_u(map, stdDev, grid, top)` | It finds the coefficients like `analysis` and also gives the uncertainty of each one. You need it when your map values have known errors. | `analysisU(map: DoubleArray, stdDev: DoubleArray, grid: Grid, top: Int)`; float: `analysisU` | `map`: the map values; `stdDev`: one standard uncertainty for all values, or one for each value; `grid`: the ring grid; `top`: the top degree | `Uncertain`. the interleaved coefficients and their variance triples |
| `wigner_d(l, beta)` | It gives the table of numbers that says how the patterns of one degree mix when you tilt the sphere. You need it to build a rotation of your own. | `wignerD(l: Int, beta: Double)`; float: `wignerD` | `l`: the degree; `beta`: the angle in radians | `DoubleArray`. the (2l+1) by (2l+1) dimensionless matrix |
| `rotate(coefficients, top, alpha, beta, gamma)` | It turns a whole sky to a new orientation. You need it when you move from one coordinate frame to another, for example from the frame of the Earth to the frame of the sky. | `rotate(coefficients: DoubleArray, top: Int, alpha: Double, beta: Double, gamma: Double)`; float: `rotate` | `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree; `alpha`: the first Euler angle in radians; `beta`: the angle in radians; `gamma`: the third Euler angle in radians | `DoubleArray`. the rotated interleaved coefficients |
| `rotate_u(coefficients, stdDev, top, alpha, beta, gamma)` | It rotates like `rotate` and also gives the uncertainty of each rotated coefficient. You need it when your coefficients have errors. | `rotateU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, alpha: Double, beta: Double, gamma: Double)`; float: `rotateU` | `coefficients`: the complex coefficients as interleaved real and imaginary values; `stdDev`: one standard uncertainty for all values, or one for each value; `top`: the top degree; `alpha`: the first Euler angle in radians; `beta`: the angle in radians; `gamma`: the third Euler angle in radians | `Uncertain`. the rotated coefficients and their variance triples |
| `power_spectrum(coefficients, top)` | It finds how strong the map is at each size of pattern. You need it to summarize a map in one curve, as is common for the sky. | `powerSpectrum(coefficients: DoubleArray, top: Int)`; float: `powerSpectrum` | `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree | `DoubleArray`. top + 1 power values |
| `power_spectrum_u(coefficients, stdDev, top)` | It finds the power spectrum like `power_spectrum`, and also gives its uncertainty and the bias that noise adds. You need it when you measure a sky with noise. | `powerSpectrumU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int)`; float: `powerSpectrumU` | `coefficients`: the complex coefficients as interleaved real and imaginary values; `stdDev`: one standard uncertainty for all values, or one for each value; `top`: the top degree | `PowerSpectrum`. the power, its uncertainty and its noise bias |
| `spin_column(spin, m, theta, count)` | It gives the spin-weighted patterns of one order for many degrees at once. You need it to build a transform of your own for fields with spin. | `spinColumn(spin: Int, m: Int, theta: Double, count: Int)`; float: `spinColumn` | `spin`: the spin weight, from -2 through 2; `m`: the order; `theta`: the colatitude in radians; `count`: the number of items or rings | `DoubleArray`. the interleaved column values |
| `spin_value(spin, m, degree, theta)` | It gives one value of the spin-weighted pattern of one degree and order. You need it to check one pattern of a field with spin. | `spinValue(spin: Int, m: Int, degree: Int, theta: Double)`; float: `spinValue` | `spin`: the spin weight, from -2 through 2; `m`: the order; `degree`: the degree; `theta`: the colatitude in radians | `Double`. the value |
| `equal_area_rings(nSide)` | It lists the rings of the equal-area pixel grid. For each ring it gives the cosine of the colatitude, the number of pixels and the first longitude. You need it to place the pixels. | `equalAreaRings(nSide: Int)`; float: `equalAreaRingsF32` | `nSide`: the n_side of the equal-area grid, from 1 through 4096 | `DoubleArray`. 3 * (4 * nSide - 1) values |
| `spin_scratch_len(top)` | It tells how many work slots the spin transforms need. Call it before you make the scratch buffer. | `spinScratchLen(top: Int)`; float: `spinScratchLenF32` | `top`: the top degree | `Long`. 5 * top + 3 elements |
| `equal_area_pixels(nSide)` | It gives the number of pixels of the equal-area grid. You need it to make a map buffer of the right size. | `equalAreaPixels(nSide: Int)`; float: `equalAreaPixelsF32` | `nSide`: the n_side of the equal-area grid, from 1 through 4096 | `Long`. 12 * nSide squared |
| `spin_coefficient_index(top, l, m)` | It tells where the coefficient of one degree and order sits in the coefficient array of a spin field. You need it to read or write one coefficient. | `spinCoefficientIndex(top: Int, l: Int, m: Int)`; float: `spinCoefficientIndexF32` | `top`: the top degree; `l`: the degree; `m`: the order | `Long`. the index |
| `spin_synthesis(spin, coefficients, top, nSide)` | It builds a map of a field with spin on the equal-area grid from its coefficients. You need it to see the field that your coefficients describe. | `spinSynthesis(spin: Int, coefficients: DoubleArray, top: Int, nSide: Int)`; float: `spinSynthesis` | `spin`: the spin weight, from -2 through 2; `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree; `nSide`: the n_side of the equal-area grid, from 1 through 4096 | `DoubleArray`. the interleaved complex map |
| `spin_analysis(spin, map, nSide, top)` | It finds the coefficients of a field with spin that you measured on the equal-area grid. You need it to see which patterns the field holds. | `spinAnalysis(spin: Int, map: DoubleArray, nSide: Int, top: Int)`; float: `spinAnalysis` | `spin`: the spin weight, from -2 through 2; `map`: the map values; `nSide`: the n_side of the equal-area grid, from 1 through 4096; `top`: the top degree | `DoubleArray`. the interleaved complex coefficients |
| `spin_analysis_refined(spin, map, nSide, top, iterations)` | It finds the coefficients like `spin_analysis` and then repeats the analysis on the part that is left over, to make the error smaller. You need it when the plain analysis is not accurate enough. | `spinAnalysisRefined(spin: Int, map: DoubleArray, nSide: Int, top: Int, iterations: Int)`; float: `spinAnalysisRefined` | `spin`: the spin weight, from -2 through 2; `map`: the map values; `nSide`: the n_side of the equal-area grid, from 1 through 4096; `top`: the top degree; `iterations`: the number of residual corrections | `DoubleArray`. the interleaved complex coefficients |
| `spin_synthesis_u(spin, coefficients, stdDev, top, nSide)` | It builds the spin map like `spin_synthesis` and also gives the variance of each pixel. You need it when your coefficients have errors. | `spinSynthesisU(spin: Int, coefficients: DoubleArray, stdDev: DoubleArray, top: Int, nSide: Int)`; float: `spinSynthesisU` | `spin`: the spin weight, from -2 through 2; `coefficients`: the complex coefficients as interleaved real and imaginary values; `stdDev`: one standard uncertainty for all values, or one for each value; `top`: the top degree; `nSide`: the n_side of the equal-area grid, from 1 through 4096 | `Uncertain`. the interleaved map and its variance triples |
| `spin_analysis_u(spin, map, stdDev, nSide, top)` | It finds the spin coefficients like `spin_analysis` and also gives the variance of each one. You need it when the pixels of your map have errors. | `spinAnalysisU(spin: Int, map: DoubleArray, stdDev: DoubleArray, nSide: Int, top: Int)`; float: `spinAnalysisU` | `spin`: the spin weight, from -2 through 2; `map`: the map values; `stdDev`: one standard uncertainty for all values, or one for each value; `nSide`: the n_side of the equal-area grid, from 1 through 4096; `top`: the top degree | `Uncertain`. the interleaved coefficients and their variance triples |
| `polar(re, im, variance)` | It turns a complex number and its uncertainty into a size and an angle, each with its own uncertainty. You need it when you want the amplitude and the phase of one coefficient. | `polar(re: Double, im: Double, variance: DoubleArray)`; float: `polar` | `re`: the real part; `im`: the imaginary part; `variance`: the variance of the real part, of the imaginary part and their covariance | `PolarResult`. the amplitude, the phase and their standard uncertainties |
| `vector_work_len(top, nSide)` | It gives the size of the complex work buffer for the vector functions. | `vectorWorkLen(top: Int, nSide: Int)`; float: `vectorWorkLenF32` | `top`: the top degree; `nSide`: the pixel side count | `Long`. the number of complex work items |
| `vector_synthesis(gradient, curl, top, radius, nSide)` | It builds the north and east maps of a tangent field from gradient and curl coefficients. | `vectorSynthesis(gradient: DoubleArray, curl: DoubleArray, top: Int, radius: Double, nSide: Int)`; float: `vectorSynthesis` | `gradient`: the gradient coefficients, interleaved real and imaginary; `curl`: the curl coefficients, interleaved real and imaginary; `top`: the top degree; `radius`: the sphere radius; `nSide`: the pixel side count | `Wind`. the north and east parts |
| `gradient_field(coefficients, top, radius, nSide)` | Same as `vector_synthesis` with no curl part: the gradient of a scalar field `S`, in units of `S` per length. | `gradientField(coefficients: DoubleArray, top: Int, radius: Double, nSide: Int)`; float: `gradientField` | `coefficients`: the scalar coefficients, interleaved real and imaginary; `top`: the top degree; `radius`: the sphere radius; `nSide`: the pixel side count | `Wind`. the north and east parts |
| `vector_analysis(north, east, nSide, top, radius, iterations)` | It finds the gradient and curl coefficients of a wind field. It reverses `vector_synthesis` (tested to 1e-4 of the largest value after refinement). | `vectorAnalysis(north: DoubleArray, east: DoubleArray, nSide: Int, top: Int, radius: Double, iterations: Int)`; float: `vectorAnalysis` | `north`: the north part of the wind map; `east`: the east part of the wind map; `nSide`: the pixel side count; `top`: the top degree; `radius`: the sphere radius; `iterations`: the refinement count; 0 is the plain call | `VectorCoefficients`. the gradient and curl coefficients |
| `divergence(north, east, nSide, top, radius, iterations)` | It gives the coefficients of the divergence of a wind field, in field unit per length. It is the Laplacian of the gradient part. | `divergence(north: DoubleArray, east: DoubleArray, nSide: Int, top: Int, radius: Double, iterations: Int)`; float: `divergence` | `north`: the north part of the wind map; `east`: the east part of the wind map; `nSide`: the pixel side count; `top`: the top degree; `radius`: the sphere radius; `iterations`: the refinement count; 0 is the plain call | `DoubleArray`. the coefficients of the divergence |
| `vertical_curl(north, east, nSide, top, radius, iterations)` | It gives the coefficients of the vertical curl of a wind field. Solid-body rotation `omega` has curl `2 omega cos(theta)`. | `verticalCurl(north: DoubleArray, east: DoubleArray, nSide: Int, top: Int, radius: Double, iterations: Int)`; float: `verticalCurl` | `north`: the north part of the wind map; `east`: the east part of the wind map; `nSide`: the pixel side count; `top`: the top degree; `radius`: the sphere radius; `iterations`: the refinement count; 0 is the plain call | `DoubleArray`. the coefficients of the vertical curl |
| `laplacian(coefficients, top, radius)` | It multiplies each coefficient of degree `l` by `-l(l+1)/R^2`, in place. | `laplacian(coefficients: DoubleArray, top: Int, radius: Double)`; float: `laplacian` | `coefficients`: the coefficients, interleaved real and imaginary; `top`: the top degree; `radius`: the sphere radius | `DoubleArray`. the new coefficients |
| `laplacian_u(coefficients, stdDev, top, radius)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. | `laplacianU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, radius: Double)`; float: `laplacianU` | `coefficients`: the coefficients, interleaved real and imaginary; `stdDev`: one standard deviation for all values, or one for each value; `top`: the top degree; `radius`: the sphere radius | `Uncertain`. the coefficients and their variance triples |
| `inverse_laplacian(coefficients, top, radius)` | It divides by `-l(l+1)/R^2`. Degree 0 has no inverse and is set to zero (the mean is lost). | `inverseLaplacian(coefficients: DoubleArray, top: Int, radius: Double)`; float: `inverseLaplacian` | `coefficients`: the coefficients, interleaved real and imaginary; `top`: the top degree; `radius`: the sphere radius | `DoubleArray`. the new coefficients |
| `inverse_laplacian_u(coefficients, stdDev, top, radius)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. | `inverseLaplacianU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, radius: Double)`; float: `inverseLaplacianU` | `coefficients`: the coefficients, interleaved real and imaginary; `stdDev`: one standard deviation for all values, or one for each value; `top`: the top degree; `radius`: the sphere radius | `Uncertain`. the coefficients and their variance triples |
| `gaussian_smooth(coefficients, top, radius, sigma)` | It multiplies degree `l` by `exp(-l(l+1) sigma^2 / (2 R^2))`, a Gaussian of width `sigma` (a length) on the sphere. | `gaussianSmooth(coefficients: DoubleArray, top: Int, radius: Double, sigma: Double)`; float: `gaussianSmooth` | `coefficients`: the coefficients, interleaved real and imaginary; `top`: the top degree; `radius`: the sphere radius; `sigma`: the Gaussian width in radians | `DoubleArray`. the new coefficients |
| `gaussian_smooth_u(coefficients, stdDev, top, radius, sigma)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. | `gaussianSmoothU(coefficients: DoubleArray, stdDev: DoubleArray, top: Int, radius: Double, sigma: Double)`; float: `gaussianSmoothU` | `coefficients`: the coefficients, interleaved real and imaginary; `stdDev`: one standard deviation for all values, or one for each value; `top`: the top degree; `radius`: the sphere radius; `sigma`: the Gaussian width in radians | `Uncertain`. the coefficients and their variance triples |
| `wigner_3j(j1, j2, j3, m1, m2, m3)` | It gives the Wigner 3j symbol `(j1 j2 j3; m1 m2 m3)`. This number says how three angular momenta couple to zero total. | `wigner3j(j1: Int, j2: Int, j3: Int, m1: Int, m2: Int, m3: Int)`; float: `wigner3jF32` | `j1`: a degree; `j2`: a degree; `j3`: a degree; `m1`: an order; `m2`: an order; `m3`: an order | `Double`. the symbol |
| `wigner_3j_range(j1, j2, m1, m2)` | It gives the smallest third degree and the number of third degrees of one family. Use the count as the length of `out` for `wigner_3j_all`. | `wigner3jRange(j1: Int, j2: Int, m1: Int, m2: Int)`; float: `wigner3jRangeF32` | `j1`: a degree; `j2`: a degree; `m1`: an order; `m2`: an order | `IntArray`. the smallest j3 and the count |
| `wigner_3j_all(j1, j2, m1, m2)` | It fills the symbols of all allowed third degrees in one call. It is the fast way to get many values. | `wigner3jAll(j1: Int, j2: Int, m1: Int, m2: Int)`; float: `wigner3jAllF32` | `j1`: a degree; `j2`: a degree; `m1`: an order; `m2`: an order | `Wigner3jFamily`. the smallest j3 and the symbols |
| `clebsch_gordan(j1, m1, j2, m2, j, m)` | It gives the Clebsch-Gordan coefficient `<j1 m1 j2 m2 | j m>`: the share of the coupled state `|j m>` in the product state `|j1 m1>|j2 m2>`. | `clebschGordan(j1: Int, m1: Int, j2: Int, m2: Int, j: Int, m: Int)`; float: `clebschGordanF32` | `j1`: a degree; `m1`: an order; `j2`: a degree; `m2`: an order; `j`: a degree; `m`: an order | `Double`. the coefficient |
| `gaunt(l1, l2, l3, m1, m2, m3)` | It gives the integral over the sphere of three spherical harmonics. You need it for the product of two patterns. | `gaunt(l1: Int, l2: Int, l3: Int, m1: Int, m2: Int, m3: Int)`; float: `gauntF32` | `l1`: a degree; `l2`: a degree; `l3`: a degree; `m1`: an order; `m2`: an order; `m3`: an order | `Double`. the coefficient |
| `mask_coupling(w, top)` | It builds the matrix that tells how much power of degree `l2` leaks into degree `l1` because of the mask. | `maskCoupling(w: DoubleArray, top: Int)`; float: `maskCoupling` | `w`: the mask power spectrum; `top`: the top degree, at most 1023 | `DoubleArray`. the (top + 1) squared matrix values |
| `bin_matrix(m, top, edges)` | It merges the matrix into bands of degrees, so the problem is small and can be solved. | `binMatrix(m: DoubleArray, top: Int, edges: IntArray)`; float: `binMatrix` | `m`: the coupling matrix; `top`: the top degree; `edges`: the ascending bin edges | `DoubleArray`. one row and column for each bin |
| `bin_spectrum(c, edges)` | It averages a spectrum over the same bands. | `binSpectrum(c: DoubleArray, edges: IntArray)`; float: `binSpectrum` | `c`: the spectrum; `edges`: the ascending bin edges | `DoubleArray`. one value for each bin |
| `decouple_work_len(n)` | Return the number of double work items of decouple. | `decoupleWorkLen(n: Int)`; float: `decoupleWorkLenF32` | `n`: the number of bins | `Long`. the number of work items |
| `decouple(k, n, c)` | It solves for the binned spectrum of the sky from the binned spectrum of the masked field. | `decouple(k: DoubleArray, n: Int, c: DoubleArray)`; float: `decouple` | `k`: the binned coupling matrix, n by n; `n`: the number of bins; `c`: the measured binned spectrum | `DoubleArray`. the sky spectrum |
| `decouple_u(k, n, c, stdDev)` | It does the same as `decouple` and also gives the uncertainty of each result. | `decoupleU(k: DoubleArray, n: Int, c: DoubleArray, stdDev: DoubleArray)`; float: `decoupleU` | `k`: the binned coupling matrix, n by n; `n`: the number of bins; `c`: the measured binned spectrum; `stdDev`: the standard deviation of the measured spectrum | `Uncertain`. the spectrum and its standard deviation |
| `apodised_cap(theta, radius, width)` | It gives the value of a smooth round mask at one colatitude. | `apodisedCap(theta: Double, radius: Double, width: Double)`; float: `apodisedCap` | `theta`: the colatitude in radians; `radius`: the cap radius in radians; `width`: the edge width in radians | `Double`. the mask value |
| `apodised_cap_work_len(top)` | Return the number of double work items of apodisedCapSpectrum. | `apodisedCapWorkLen(top: Int)`; float: `apodisedCapWorkLenF32` | `top`: the top degree | `Long`. the number of work items |
| `apodised_cap_spectrum(radius, width, top)` | It gives `W(l)` of that cap, ready for `mask_coupling`. | `apodisedCapSpectrum(radius: Double, width: Double, top: Int)`; float: `apodisedCapSpectrum` | `radius`: the cap radius in radians; `width`: the edge width in radians; `top`: the top degree, at most 2046 | `DoubleArray`. top + 1 values |
| `apodised_cap_i64()` | Not in this package. | none | none | none |
| `apodised_cap_ratio()` | Not in this package. | none | none | none |
| `divergence_i64()` | Not in this package. | none | none | none |
| `divergence_ratio()` | Not in this package. | none | none | none |
| `gaussian_smooth_i64()` | Not in this package. | none | none | none |
| `gaussian_smooth_ratio()` | Not in this package. | none | none | none |
| `inverse_laplacian_i64()` | Not in this package. | none | none | none |
| `inverse_laplacian_ratio()` | Not in this package. | none | none | none |
| `laplacian_i64()` | Not in this package. | none | none | none |
| `laplacian_ratio()` | Not in this package. | none | none | none |
| `legendre_value_i64()` | Not in this package. | none | none | none |
| `legendre_value_ratio()` | Not in this package. | none | none | none |
| `spin_value_i64()` | Not in this package. | none | none | none |
| `spin_value_ratio()` | Not in this package. | none | none | none |
| `synthesis_at_i64()` | Not in this package. | none | none | none |
| `synthesis_at_ratio()` | Not in this package. | none | none | none |
| `vector_analysis_i64()` | Not in this package. | none | none | none |
| `vector_analysis_ratio()` | Not in this package. | none | none | none |
| `vertical_curl_i64()` | Not in this package. | none | none | none |
| `vertical_curl_ratio()` | Not in this package. | none | none | none |
<!-- functions:end -->

## Release notes

- 0.1.0: first Kotlin package. It is a thin layer over the Java package and covers every function that the Java package has, in `Double` and `Float`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: `bin_spectrum_u`. The measured Rust form has its own binding task.
