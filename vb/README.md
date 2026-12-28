# ricemath-sht for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

This library does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also rotates coefficients, finds the power at each degree, and
carries the uncertainty of your samples through each step.

This page is for VB.NET with .NET 10 or newer. Visual Basic calls the .NET assembly
`RiceMath.Sht` of this repository, the same assembly that C# uses. There is no second
wrapper. VBA in Office is not covered: for Excel, read the page [Excel](../docs/excel.md).

## Install

You need the .NET 10 SDK and the C library `ricemath_sht_capi`. This package is not on a
package index: use the source. Run these steps in a copy of this repository:

```text
cargo build --release -p ricemath-sht-capi
```

Add a project reference to the assembly in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="<path of the copy>/csharp/src/RiceMath.Sht.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_SHT_LIB` to the built C library, for example
`target/release/libricemath_sht_capi.so`. The file name is `ricemath_sht_capi.dll` on Windows
and `libricemath_sht_capi.dylib` on macOS.

## Example

```vb
Imports RiceMath.Sht

Module Example
    Sub Main()
        Console.WriteLine("index=" & Sht.CoefficientIndex(2, 2, 1))
        Dim power As Double() = Sht.PowerSpectrum(New ReadOnlySpan(Of Double)(New Double() {1.0625, 0.0}), 0)
        Console.WriteLine("power=" & power(0))
    End Sub
End Module
```

Output:

```text
index=4
power=1.12890625
```

This example uses only functions that take numbers.

## Rules for all functions

- Angles are in radians. Cosines are dimensionless.
- A complex array holds the real part, then the imaginary part, for each number.
- A variance array holds the variance of the real part, the variance of the imaginary part and the covariance, for each number.
- Coefficients of a real map use order first, then degree. Their count is `(top+1)*(top+2)/2`.
- Each function has a `Double` form. A `Single` argument or array gives the `Single` form. A function with no such argument has the name of the `Double` form and `F32` at the end.
- A method keeps no memory after it returns. It is safe to call from many threads.

## Errors

A rejected input throws `ShtException`. `Kind` is an `ErrorKind`: `Invalid`, `Length`,
`Overflow`, `NullBuffer` or `Internal`. `Argument` names the argument. `Reason` gives the
reason. The process goes on.

```vb
Try
    Sht.Synthesis(New ReadOnlySpan(Of Double)(New Double(1) {}), 1, New Grid(GridFamily.GaussLegendre, 2, 5))
Catch e As ShtException
    Console.WriteLine(e.Kind.ToString() & " " & e.Argument & " " & e.Reason)
End Try
```

Output:

```text
Length coefficients wrong buffer length
```

## Results with a standard deviation

A function with `U` at the end of its name takes the argument `stdDev`. Give one value for
all samples, or one value for each part of each sample. It returns `Uncertain`: `Value` is
the result, as the plain function gives it, and `Uncertainty` is its standard uncertainty.
For complex results, `Uncertainty` holds the variance of the real part, the variance of the
imaginary part and the covariance. `PowerSpectrumU` returns `PowerSpectrum` with the fields
`Power`, `Uncertainty` and `NoiseBias`. `Polar` returns `PolarResult` with the fields
`Amplitude`, `AmplitudeStdDev`, `Phase` and `PhaseStdDev`.

## Functions

The table has one line for each function. It gives the call in `RiceMath.Sht`. Each call
has the `Single` form that the C# page describes. The C# page [C# and .NET](../csharp/README.md)
has the argument types of each call.

| Function | What it does | Visual Basic call |
| --- | --- | --- |
| `gauss_legendre_rings(count)` | It gives the rings of a grid that is best for adding up a function on a sphere. For each ring it gives the cosine of the colatitude and a weight. You need it when you want the grid of a Gauss–Legendre transform. | `Sht.GaussLegendreRings`; Single: `Sht.GaussLegendreRingsF32` |
| `legendre_column(m, cosine, count)` | It gives the latitude part of the wave patterns of one order, for many degrees at once. You need it to build your own transform or to check a pattern. | `Sht.LegendreColumn`; Single: same name, `Single` arguments |
| `legendre_value(m, degree, x)` | It gives one value of the latitude part of one wave pattern. You need it when you want one degree, not a whole column. | `Sht.LegendreValue`; Single: same name, `Single` arguments |
| `ring_weights(rings)` | It gives the rings and the weights for any of the four grid families. You need it when you want to see or reuse the rings that a transform uses. | `Sht.RingWeights`; Single: `Sht.RingWeightsF32` |
| `coefficient_index(top, l, m)` | It tells where the coefficient of one degree and one order sits in the coefficient array. You need it to read or write a single coefficient. | `Sht.CoefficientIndex`; Single: `Sht.CoefficientIndexF32` |
| `grid_scratch_len(grid, top)` | It tells how many work slots a transform needs for a given grid and top degree. Call it before you make the scratch buffer. It is a method of `Grid`. | `Sht.GridScratchLen`; Single: `Sht.GridScratchLenF32` |
| `synthesis_at(coefficients, top, longitude, cosine)` | It gives the value of the map at one point on the sphere, from the coefficients. You need it for a single location. For a whole grid use `synthesis`. | `Sht.SynthesisAt`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `synthesis(coefficients, top, grid)` | It builds a map from coefficients on a ring grid. You need it to see the sky or the field that your coefficients describe. | `Sht.Synthesis`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `analysis(map, grid, top)` | It finds the coefficients of a map that you measured on a ring grid. You need it to learn which wave patterns the map holds. | `Sht.Analysis`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `synthesis_u(coefficients, stdDev, top, grid)` | It builds the map like `synthesis` and also gives the uncertainty of each map value. You need it when your coefficients have known errors. | `Sht.SynthesisU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `analysis_u(map, stdDev, grid, top)` | It finds the coefficients like `analysis` and also gives the uncertainty of each one. You need it when your map values have known errors. | `Sht.AnalysisU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `wigner_d(l, beta)` | It gives the table of numbers that says how the patterns of one degree mix when you tilt the sphere. You need it to build a rotation of your own. | `Sht.WignerD`; Single: same name, `Single` arguments |
| `rotate(coefficients, top, alpha, beta, gamma)` | It turns a whole sky to a new orientation. You need it when you move from one coordinate frame to another, for example from the frame of the Earth to the frame of the sky. | `Sht.Rotate`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `rotate_u(coefficients, stdDev, top, alpha, beta, gamma)` | It rotates like `rotate` and also gives the uncertainty of each rotated coefficient. You need it when your coefficients have errors. | `Sht.RotateU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `power_spectrum(coefficients, top)` | It finds how strong the map is at each size of pattern. You need it to summarize a map in one curve, as is common for the sky. | `Sht.PowerSpectrum`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `power_spectrum_u(coefficients, stdDev, top)` | It finds the power spectrum like `power_spectrum`, and also gives its uncertainty and the bias that noise adds. You need it when you measure a sky with noise. | `Sht.PowerSpectrumU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `spin_column(spin, m, theta, count)` | It gives the spin-weighted patterns of one order for many degrees at once. You need it to build a transform of your own for fields with spin. | `Sht.SpinColumn`; Single: same name, `Single` arguments |
| `spin_value(spin, m, degree, theta)` | It gives one value of the spin-weighted pattern of one degree and order. You need it to check one pattern of a field with spin. | `Sht.SpinValue`; Single: same name, `Single` arguments |
| `equal_area_rings(nSide)` | It lists the rings of the equal-area pixel grid. For each ring it gives the cosine of the colatitude, the number of pixels and the first longitude. You need it to place the pixels. | `Sht.EqualAreaRings`; Single: `Sht.EqualAreaRingsF32` |
| `spin_scratch_len(top)` | It tells how many work slots the spin transforms need. Call it before you make the scratch buffer. | `Sht.SpinScratchLen`; Single: `Sht.SpinScratchLenF32` |
| `equal_area_pixels(nSide)` | It gives the number of pixels of the equal-area grid. You need it to make a map buffer of the right size. | `Sht.EqualAreaPixels`; Single: `Sht.EqualAreaPixelsF32` |
| `spin_coefficient_index(top, l, m)` | It tells where the coefficient of one degree and order sits in the coefficient array of a spin field. You need it to read or write one coefficient. | `Sht.SpinCoefficientIndex`; Single: `Sht.SpinCoefficientIndexF32` |
| `spin_synthesis(spin, coefficients, top, nSide)` | It builds a map of a field with spin on the equal-area grid from its coefficients. You need it to see the field that your coefficients describe. | `Sht.SpinSynthesis`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `spin_analysis(spin, map, nSide, top)` | It finds the coefficients of a field with spin that you measured on the equal-area grid. You need it to see which patterns the field holds. | `Sht.SpinAnalysis`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `spin_analysis_refined(spin, map, nSide, top, iterations)` | It finds the coefficients like `spin_analysis` and then repeats the analysis on the part that is left over, to make the error smaller. You need it when the plain analysis is not accurate enough. | `Sht.SpinAnalysisRefined`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `spin_synthesis_u(spin, coefficients, stdDev, top, nSide)` | It builds the spin map like `spin_synthesis` and also gives the variance of each pixel. You need it when your coefficients have errors. | `Sht.SpinSynthesisU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `spin_analysis_u(spin, map, stdDev, nSide, top)` | It finds the spin coefficients like `spin_analysis` and also gives the variance of each one. You need it when the pixels of your map have errors. | `Sht.SpinAnalysisU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `polar(re, im, variance)` | It turns a complex number and its uncertainty into a size and an angle, each with its own uncertainty. You need it when you want the amplitude and the phase of one coefficient. | `Sht.Polar`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `vector_work_len(top, nSide)` | It gives the size of the complex work buffer for the vector functions. | `Sht.VectorWorkLen`; Single: `Sht.VectorWorkLenF32` |
| `vector_synthesis(gradient, curl, top, radius, nSide)` | It builds the north and east maps of a tangent field from gradient and curl coefficients. | `Sht.VectorSynthesis`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `gradient_field(coefficients, top, radius, nSide)` | Same as `vector_synthesis` with no curl part: the gradient of a scalar field `S`, in units of `S` per length. | `Sht.GradientField`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `vector_analysis(north, east, nSide, top, radius, iterations)` | It finds the gradient and curl coefficients of a wind field. It reverses `vector_synthesis` (tested to 1e-4 of the largest value after refinement). | `Sht.VectorAnalysis`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `divergence(north, east, nSide, top, radius, iterations)` | It gives the coefficients of the divergence of a wind field, in field unit per length. It is the Laplacian of the gradient part. | `Sht.Divergence`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `vertical_curl(north, east, nSide, top, radius, iterations)` | It gives the coefficients of the vertical curl of a wind field. Solid-body rotation `omega` has curl `2 omega cos(theta)`. | `Sht.VerticalCurl`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `laplacian(coefficients, top, radius)` | It multiplies each coefficient of degree `l` by `-l(l+1)/R^2`, in place. | `Sht.Laplacian`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `laplacian_u(coefficients, stdDev, top, radius)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. | `Sht.LaplacianU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `inverse_laplacian(coefficients, top, radius)` | It divides by `-l(l+1)/R^2`. Degree 0 has no inverse and is set to zero (the mean is lost). | `Sht.InverseLaplacian`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `inverse_laplacian_u(coefficients, stdDev, top, radius)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. | `Sht.InverseLaplacianU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `gaussian_smooth(coefficients, top, radius, sigma)` | It multiplies degree `l` by `exp(-l(l+1) sigma^2 / (2 R^2))`, a Gaussian of width `sigma` (a length) on the sphere. | `Sht.GaussianSmooth`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `gaussian_smooth_u(coefficients, stdDev, top, radius, sigma)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. | `Sht.GaussianSmoothU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `wigner_3j(j1, j2, j3, m1, m2, m3)` | It gives the Wigner 3j symbol `(j1 j2 j3; m1 m2 m3)`. This number says how three angular momenta couple to zero total. | `Sht.Wigner3j`; Single: `Sht.Wigner3jF32` |
| `wigner_3j_range(j1, j2, m1, m2)` | It gives the smallest third degree and the number of third degrees of one family. Use the count as the length of `out` for `wigner_3j_all`. | `Sht.Wigner3jRange`; Single: `Sht.Wigner3jRangeF32` |
| `wigner_3j_all(j1, j2, m1, m2)` | It fills the symbols of all allowed third degrees in one call. It is the fast way to get many values. | `Sht.Wigner3jAll`; Single: `Sht.Wigner3jAllF32` |
| `clebsch_gordan(j1, m1, j2, m2, j, m)` | It gives the Clebsch-Gordan coefficient `<j1 m1 j2 m2 | `Sht.ClebschGordan`; Single: `Sht.ClebschGordanF32` |
| `gaunt(l1, l2, l3, m1, m2, m3)` | It gives the integral over the sphere of three spherical harmonics. You need it for the product of two patterns. | `Sht.Gaunt`; Single: `Sht.GauntF32` |
| `mask_coupling(w, top)` | It builds the matrix that tells how much power of degree `l2` leaks into degree `l1` because of the mask. | `Sht.MaskCoupling`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `bin_matrix(m, top, edges)` | It merges the matrix into bands of degrees, so the problem is small and can be solved. | `Sht.BinMatrix`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `bin_spectrum(c, edges)` | It averages a spectrum over the same bands. | `Sht.BinSpectrum`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `decouple_work_len(n)` | Return the number of double work items of decouple. | `Sht.DecoupleWorkLen`; Single: `Sht.DecoupleWorkLenF32` |
| `decouple(k, n, c)` | It solves for the binned spectrum of the sky from the binned spectrum of the masked field. | `Sht.Decouple`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `decouple_u(k, n, c, stdDev)` | It does the same as `decouple` and also gives the uncertainty of each result. | `Sht.DecoupleU`: not callable from Visual Basic (it takes a `ReadOnlySpan`) |
| `apodised_cap(theta, radius, width)` | It gives the value of a smooth round mask at one colatitude. | `Sht.ApodisedCap`; Single: same name, `Single` arguments |
| `apodised_cap_work_len(top)` | Return the number of double work items of apodisedCapSpectrum. | `Sht.ApodisedCapWorkLen`; Single: `Sht.ApodisedCapWorkLenF32` |
| `apodised_cap_spectrum(radius, width, top)` | It gives `W(l)` of that cap, ready for `mask_coupling`. | `Sht.ApodisedCapSpectrum`; Single: same name, `Single` arguments |

## Release notes

No release yet. The Visual Basic page is a guide to the C# assembly.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
