# ricemath-sht for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

This library does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also rotates coefficients, computes the power at each degree,
and carries the uncertainty of your samples through each step. It is the assembly
`RiceMath.Sht` for .NET 10. It calls the ricemath-sht C library with source-generated
P/Invoke (`LibraryImport`). It has no other package.

## Install

You need the .NET 10 SDK.

Until then, build it from the source. Run these steps in a copy of this repository:

```text
cargo build --release -p ricemath-sht-capi
dotnet build csharp/src/RiceMath.Sht.csproj
dotnet add reference <path of the copy>/csharp/src/RiceMath.Sht.csproj
```

Then set the environment variable `RICEMATH_SHT_LIB` to the C library file, for example
`target/release/libricemath_sht_capi.so`.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.Sht
```

The package has the C library in `runtimes/<rid>/native/` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64`, `win-x64` and `win-arm64`.
No platform is left out. The package has no other package as a dependency.

The loader looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_SHT_LIB`.
2. The file `runtimes/<rid>/native/<file>` next to your program (the place of a package).
3. The system search for the file name.

The file name is `libricemath_sht_capi.so` on Linux, `libricemath_sht_capi.dylib` on macOS
and `ricemath_sht_capi.dll` on Windows. When none works, the error names the variable and the
file name. `Sht.LibraryFileName` gives the name for your platform.

## Example

```csharp
using RiceMath.Sht;

Console.WriteLine("index=" + Sht.CoefficientIndex(2, 2, 1));
double[] power = Sht.PowerSpectrum(new[] { 1.0625, 0.0 }, 0);
Console.WriteLine("power=" + power[0]);
```

Output:

```text
index=4
power=1.12890625
```

### F#

```fsharp
open RiceMath.Sht

printfn "index=%d" (Sht.CoefficientIndex(2, 2, 1))
let power = Sht.PowerSpectrum(System.ReadOnlySpan<double>([| 1.0625; 0.0 |]), 0)
printfn "power=%s" (string power.[0])
```

### Visual Basic

Visual Basic cannot use `ReadOnlySpan` arguments directly, so pass the span of an array with `New ReadOnlySpan(Of Double)`.
Functions that return only a number work as they are:

```vb
Imports RiceMath.Sht

Module Example
    Sub Main()
        Console.WriteLine("index=" & Sht.CoefficientIndex(2, 2, 1))
        Console.WriteLine("pixels=" & Sht.EqualAreaPixels(2))
    End Sub
End Module
```

Output:

```text
index=4
pixels=48
```

## Rules for all functions

- Angles are in radians. Cosines are dimensionless.
- A complex array holds the real part, then the imaginary part, for each number.
- A variance array holds the variance of the real part, the variance of the imaginary
  part and the covariance, for each number.
- Coefficients of a real map use order first, then degree. Their count is `(top+1)*(top+2)/2`.
- Spin coefficients use signed orders. Their count is `(top+1)*(top+1)`.
- Each method has a `double` form. Where it has a `float` argument or array, the `float`
  form is an overload. Where it has none, the `float` form has the name of the `double` form
  and `F32` at the end.
- A slice argument is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`. An array converts to it.
- The `stdDev` argument has its own method with `U` at the end, for example `SynthesisU`,
  because its result has more parts. Pass one value for all samples, or one value for each part of each sample.
- A method keeps no memory after it returns. It is safe to call from many threads.
- The C library has no callback. So no method takes a delegate, and no function is left out.

## Errors

A rejected input throws `ShtException`. `Kind` is an `ErrorKind`: `Invalid`, `Length`,
`Overflow`, `NullBuffer` or `Internal`. `Argument` names the argument. `Reason` gives the reason.
The process goes on. The library never returns a status number.

```csharp
try
{
    Sht.Synthesis(new double[2], 1, new Grid(GridFamily.GaussLegendre, 2, 5));
}
catch (ShtException e)
{
    Console.WriteLine(e.Kind + " " + e.Argument + " " + e.Reason);
}
```

Output:

```text
Length coefficients wrong buffer length
```

## Types

- `Grid(GridFamily Family, int Count, int Longitudes)`: the ring family, the number of rings and the number of longitudes on each ring. `GridFamily` is `GaussLegendre`, `ClenshawCurtis`, `Fejer` or `DriscollHealy`.
- `Rings(Cosines, Weights)`, `Uncertain(Value, Uncertainty)`, `PowerSpectrum(Power, Uncertainty, NoiseBias)` and `PolarResult(Amplitude, AmplitudeStdDev, Phase, PhaseStdDev)` are `readonly record struct` types. Each has a `32` form (`Rings32`) with `float` arrays.

## Functions

Each function below has a `double` form. The `float` form is described in the rules above.

### `GaussLegendreRings(int count)`

**Inputs:** `count`, the number of rings. **Result:** `Rings`: the ring cosines and the quadrature weights. `GaussLegendreRingsF32` is the `float` form.

### `LegendreColumn(int m, double cosine, int count)`

**Inputs:** the order `m`, the cosine of the colatitude, and the number of degrees `count`. **Result:** the normalised associated Legendre values for degrees `m` to `m+count-1`.

### `LegendreValue(int m, int degree, double x)`

**Inputs:** the order, the degree and the cosine `x`. **Result:** one normalised associated Legendre value.

### `RingWeights(Grid rings)`

**Inputs:** a grid. Its `Longitudes` field is ignored. **Result:** `Rings` of the selected family. `RingWeightsF32` is the `float` form.

### `CoefficientIndex(int top, int l, int m)`

**Inputs:** the top degree, the degree and the order. **Result:** the index of the coefficient in order-first storage, as a `long`. `CoefficientIndexF32` is the `float` form.

### `GridScratchLen(Grid grid, int top)`

**Inputs:** a grid and the top degree. **Result:** the scratch length, in numbers, that a grid transform needs. `GridScratchLenF32` is the `float` form.

### `SynthesisAt(ReadOnlySpan<double> coefficients, int top, double longitude, double cosine)`

**Inputs:** complex coefficients, the top degree, the longitude in radians and the cosine of the colatitude. **Result:** the map value at that point.

### `Synthesis(ReadOnlySpan<double> coefficients, int top, Grid grid)`

**Inputs:** complex coefficients, the top degree and a grid. **Result:** the map, ring by ring, with `Count * Longitudes` values.

### `Analysis(ReadOnlySpan<double> map, Grid grid, int top)`

**Inputs:** a map, a grid and the top degree. **Result:** complex coefficients.

### `SynthesisU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, Grid grid)`

**Inputs:** as `Synthesis`, and the standard deviation of the coefficients. **Result:** `Uncertain`: the map and its standard uncertainty.

### `AnalysisU(ReadOnlySpan<double> map, ReadOnlySpan<double> stdDev, Grid grid, int top)`

**Inputs:** as `Analysis`, and the standard deviation of the samples. **Result:** `Uncertain`: the coefficients and their variance array.

### `WignerD(int l, double beta)`

**Inputs:** the degree and the angle `beta` in radians. **Result:** the `(2l+1) x (2l+1)` Wigner small-d matrix.

### `Rotate(ReadOnlySpan<double> coefficients, int top, double alpha, double beta, double gamma)`

**Inputs:** complex coefficients, the top degree and three Euler angles in radians. **Result:** the rotated coefficients, as a new array.

### `RotateU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, double alpha, double beta, double gamma)`

**Inputs:** as `Rotate`, and the standard deviation of the coefficients. **Result:** `Uncertain`: the rotated coefficients and their variance array.

### `PowerSpectrum(ReadOnlySpan<double> coefficients, int top)`

**Inputs:** complex coefficients and the top degree. **Result:** the power at each degree from 0 to `top`.

### `PowerSpectrumU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top)`

**Inputs:** as `PowerSpectrum`, and the standard deviation of the coefficients. **Result:** `PowerSpectrum`: the power, its standard uncertainty and the noise bias.

### `SpinColumn(int spin, int m, double theta, int count)`

**Inputs:** the spin, the signed order, the colatitude `theta` in radians and the number of degrees. **Result:** the spin-weighted values for `count` degrees.

### `SpinValue(int spin, int m, int degree, double theta)`

**Inputs:** the spin, the signed order, the degree and the colatitude in radians. **Result:** one spin-weighted value.

### `EqualAreaRings(int nSide)`

**Inputs:** the resolution `nSide`. **Result:** for each of the `4*nSide-1` rings, the cosine, the weight and the longitude count, in three runs. `EqualAreaRingsF32` is the `float` form.

### `SpinScratchLen(int top)`

**Inputs:** the top degree. **Result:** the scratch length, in numbers, that a spin transform needs. `SpinScratchLenF32` is the `float` form.

### `EqualAreaPixels(int nSide)`

**Inputs:** the resolution. **Result:** the pixel count, `12*nSide*nSide`. `EqualAreaPixelsF32` is the `float` form.

### `SpinCoefficientIndex(int top, int l, int m)`

**Inputs:** the top degree, the degree and the signed order. **Result:** the index of the spin coefficient. `SpinCoefficientIndexF32` is the `float` form.

### `SpinSynthesis(int spin, ReadOnlySpan<double> coefficients, int top, int nSide)`

**Inputs:** the spin, complex spin coefficients, the top degree and the resolution. **Result:** the complex map on the equal-area pixels.

### `SpinAnalysis(int spin, ReadOnlySpan<double> map, int nSide, int top)`

**Inputs:** the spin, a complex map on the equal-area pixels, the resolution and the top degree. **Result:** complex spin coefficients.

### `SpinAnalysisRefined(int spin, ReadOnlySpan<double> map, int nSide, int top, int iterations)`

**Inputs:** as `SpinAnalysis`, and the number of refinement steps. **Result:** complex spin coefficients after the steps.

### `SpinSynthesisU(int spin, ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, int nSide)`

**Inputs:** as `SpinSynthesis`, and the standard deviation of the coefficients. **Result:** `Uncertain`: the map and its variance array.

### `SpinAnalysisU(int spin, ReadOnlySpan<double> map, ReadOnlySpan<double> stdDev, int nSide, int top)`

**Inputs:** as `SpinAnalysis`, and the standard deviation of the samples. **Result:** `Uncertain`: the coefficients and their variance array.

### `Polar(double re, double im, ReadOnlySpan<double> variance)`

**Inputs:** the real and imaginary parts, and three variance values (real, imaginary, covariance). **Result:** `PolarResult`: the amplitude, its standard uncertainty, the phase in radians from `-pi` to `pi`, and its standard uncertainty in radians.

### `VectorWorkLen(int top, int nSide)`

**Inputs:** the top degree and `nSide`. **Result:** `long`: the number of complex work items. The `float` form is `VectorWorkLenF32`.

### `VectorSynthesis(ReadOnlySpan<double> gradient, ReadOnlySpan<double> curl, int top, double radius, int nSide)`

**Inputs:** gradient and curl coefficients (interleaved real and imaginary), the top degree, the sphere radius, `nSide`. **Result:** `Wind`: north and east parts on the equal-area pixels, in field units divided by the radius unit.

### `GradientField(ReadOnlySpan<double> coefficients, int top, double radius, int nSide)`

**Inputs:** scalar coefficients, top degree, radius, `nSide`. **Result:** `Wind`: the north and east parts of the gradient.

### `VectorAnalysis(ReadOnlySpan<double> north, ReadOnlySpan<double> east, int nSide, int top, double radius, int iterations)`

**Inputs:** the wind map, `nSide`, top degree, radius, and the refinement count (0 for the plain call). **Result:** `VectorCoefficients`: gradient and curl coefficients.

### `Divergence(ReadOnlySpan<double> north, ReadOnlySpan<double> east, int nSide, int top, double radius, int iterations)`

**Inputs:** as `VectorAnalysis`. **Result:** The coefficients of the divergence.

### `VerticalCurl(ReadOnlySpan<double> north, ReadOnlySpan<double> east, int nSide, int top, double radius, int iterations)`

**Inputs:** as `VectorAnalysis`. **Result:** The coefficients of the vertical curl.

### `Laplacian(ReadOnlySpan<double> coefficients, int top, double radius)`

**Inputs:** coefficients, top degree, radius. **Result:** A copy with each coefficient times `-l(l+1)/radius^2`.

### `InverseLaplacian(ReadOnlySpan<double> coefficients, int top, double radius)`

**Inputs:** as `Laplacian`. **Result:** A copy divided by the eigenvalue. Degree 0 becomes zero.

### `GaussianSmooth(ReadOnlySpan<double> coefficients, int top, double radius, double sigma)`

**Inputs:** as `Laplacian`, and the Gaussian width `sigma` in radians. **Result:** The smoothed copy.

### `LaplacianU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, double radius)`

**Inputs:** as `Laplacian`, and the standard deviation of the coefficients. **Result:** `Uncertain`: the coefficients and their variance array.

### `InverseLaplacianU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, double radius)`

**Inputs:** as `LaplacianU`. **Result:** `Uncertain`.

### `GaussianSmoothU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, double radius, double sigma)`

**Inputs:** as `GaussianSmooth`, and the standard deviation. **Result:** `Uncertain`.

### `Wigner3j(int j1, int j2, int j3, int m1, int m2, int m3)`

**Inputs:** degrees and orders. `j1` and `j2` are at most 1023. **Result:** One symbol (0 for a forbidden combination). The `float` form is `Wigner3jF32`.

### `Wigner3jRange(int j1, int j2, int m1, int m2)`

**Inputs:** as `Wigner3j`, without `j3`. **Result:** The smallest `j3` and the count of `j3` values. The `float` form is `Wigner3jRangeF32`.

### `Wigner3jAll(int j1, int j2, int m1, int m2)`

**Inputs:** as `Wigner3jRange`. **Result:** `Wigner3jFamily`: the smallest `j3` and every symbol. The `float` form is `Wigner3jAllF32`.

### `ClebschGordan(int j1, int m1, int j2, int m2, int j, int m)`

**Inputs:** degrees and orders. **Result:** One coefficient. The `float` form is `ClebschGordanF32`.

### `Gaunt(int l1, int l2, int l3, int m1, int m2, int m3)`

**Inputs:** degrees and orders. **Result:** The integral of three spherical harmonics. The `float` form is `GauntF32`.

### `MaskCoupling(ReadOnlySpan<double> w, int top)`

**Inputs:** the mask spectrum `W(l)`, top degree (at most 1023). **Result:** The `(top+1)^2` coupling matrix, row by row.

### `BinMatrix(ReadOnlySpan<double> m, int top, ReadOnlySpan<int> edges)`

**Inputs:** a coupling matrix, top degree, ascending bin edges. **Result:** The binned matrix, one row and column for each bin.

### `BinSpectrum(ReadOnlySpan<double> c, ReadOnlySpan<int> edges)`

**Inputs:** a spectrum and bin edges. **Result:** The mean in each bin.

### `DecoupleWorkLen(int n)`

**Inputs:** the number of bins. **Result:** `long`: double work items. The `float` form is `DecoupleWorkLenF32`.

### `Decouple(ReadOnlySpan<double> k, int n, ReadOnlySpan<double> c)`

**Inputs:** a binned matrix `k` (`n` by `n`), `n`, a measured binned spectrum `c`. **Result:** The sky spectrum. A matrix that cannot be solved gives an error that names `k`: use wider bins.

### `DecoupleU(ReadOnlySpan<double> k, int n, ReadOnlySpan<double> c, ReadOnlySpan<double> stdDev)`

**Inputs:** as `Decouple`, and the standard deviation of `c`. **Result:** `Uncertain`: the spectrum and its standard deviation.

### `ApodisedCap(double theta, double radius, double width)`

**Inputs:** colatitude, cap radius and edge width, in radians. **Result:** The mask value.

### `ApodisedCapWorkLen(int top)`

**Inputs:** the top degree. **Result:** `long`: double work items. The `float` form is `ApodisedCapWorkLenF32`.

### `ApodisedCapSpectrum(double radius, double width, int top)`

**Inputs:** cap radius and width in radians, top degree (at most 2046). **Result:** The power spectrum `W(l)` for degrees 0 to `top`.

The vector, Wigner and mask functions also exist for `float`, with the same names (a suffix `F32` where the inputs are integers). A wrong argument raises `ShtException` with the argument name.

## Release notes

- 0.1.0: first C# binding. It covers every function of the C library in `double` and `float`.

More: [ricemath-sht on GitHub](https://github.com/ricemath/ricemath-sht/tree/main/csharp) .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
