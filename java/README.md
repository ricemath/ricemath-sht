# ricemath-sht for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

This library does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also rotates coefficients, computes the power at each degree,
and carries the uncertainty of your samples through each step. It has the package
`com.ricemath.sht`. It calls the ricemath-sht C library with the Java Foreign Function
and Memory API. It has no JNI code and no other Java package.

## Install from the source

Until then, build it from the source. See "Install from the repository" below: build the C library with `cargo build --release -p ricemath-sht-capi`, compile with `javac --release 22`, make a jar with `jar --create`, and name the C library in the system property `ricemath.sht.lib`.

## Install from Maven Central

When the package is on Maven Central, this command installs it:

Add one dependency. The jar holds the C library for each platform, so you install no C library.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-sht</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-sht:0.1.0'
```

The jar holds these platforms: linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64,
windows-x86_64 and windows-aarch64. The loader reads `native/<os>-<arch>/<file>` from the jar,
writes it to a private temporary folder and loads it. On another platform the error names the
platform and the property `ricemath.sht.lib`.

## Install from the repository

You need Java 22 or later and the C library `ricemath_sht_capi`.
Build the C library from the repository:

```sh
cargo build --offline --release -p ricemath-sht-capi
```

Compile the package with `--release 22`:

```sh
javac --release 22 -d classes $(find java/src/main/java -name '*.java')
```

Run your program with native access allowed. Name the library file in a system property:

To make a jar of the classes, run:

```sh
jar --create --file ricemath-sht.jar -C classes .
```

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.sht.lib=target/release/libricemath_sht_capi.so -cp classes Example
```

The library is found in this order:

1. The file named by the system property `ricemath.sht.lib`.
2. The file named by the environment variable `RICEMATH_SHT_LIB`.
3. The library packed in the jar for your platform.
4. The system library path.

When none works, the error names the property `ricemath.sht.lib` and the expected
file name (`libricemath_sht_capi.so` on Linux, `libricemath_sht_capi.dylib` on macOS,
`ricemath_sht_capi.dll` on Windows).

## Example

```java
import com.ricemath.sht.Sht;

public final class Example {
    public static void main(String[] args) {
        System.out.println("index=" + Sht.coefficientIndex(2, 2, 1));
        double[] power = Sht.powerSpectrum(new double[] {1.0625, 0.0}, 0);
        System.out.println("power=" + power[0]);
    }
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
- Each function has a `double` form. Where it has a `float` argument or array, the `float`
  form is an overload. Where it has none, the `float` form has the name of the `double` form
  and `F32` at the end.
- The `std_dev` argument has its own function with `U` at the end, for example `synthesisU`.
  Pass one value for all samples, or one value for each part of each sample.
- A method keeps no memory after it returns. It is safe to call from many threads.
- The C library has no callback. So no function needs a functional interface,
  and no function is left out.

## Errors

A rejected input throws `ShtException`. It is an unchecked exception.
`kind()` gives an `ErrorKind`: `INVALID`, `LENGTH`, `OVERFLOW`, `NULL_BUFFER` or `INTERNAL`.
`argument()` names the argument. `reason()` gives the reason. The process goes on.
The library never returns a status number.

```java
try {
    Sht.synthesis(new double[2], 1, new Grid(Grid.Family.GAUSS_LEGENDRE, 2, 5));
} catch (ShtException e) {
    System.out.println(e.kind() + " " + e.argument() + " " + e.reason());
}
```

Output:

```text
LENGTH coefficients wrong buffer length
```

## Functions

The package has these classes: `Sht` (the functions), `Grid` (ring family, ring count
and longitudes), `ShtException` and `ErrorKind`. The records `Rings`, `Uncertain`,
`PowerSpectrum` and `PolarResult` are nested in `Sht`. Each has a `32` form with `float` fields.

### `gaussLegendreRings(int count)`

It gives the rings of a grid that is best for adding up a function on a sphere. For each ring it gives the cosine of the colatitude and a weight. You need it when you want the grid of a Gauss–Legendre transform.

**Inputs:** `count`: the number of items or rings.

**Result:** `Rings`. The cosines of the colatitudes, from the north pole to the south pole, and the weight of each ring. The weights add up to 2.

The `float` form is `gaussLegendreRingsF32` and returns the `float` types.

### `legendreColumn(int m, double cosine, int count)`

It gives the latitude part of the wave patterns of one order, for many degrees at once. You need it to build your own transform or to check a pattern.

**Inputs:** `m`: the order; `cosine`: the cosine of the colatitude, dimensionless; `count`: the number of items or rings.

**Result:** `double[]`. `out[i]` is the value for degree `m + i`, with unit norm and the Condon–Shortley sign.

A `float` form takes `float` arguments and returns the `float` types.

### `legendreValue(int m, int degree, double x)`

It gives one value of the latitude part of one wave pattern. You need it when you want one degree, not a whole column.

**Inputs:** `m`: the order; `degree`: the degree; `x`: the cosine argument, dimensionless.

**Result:** `double`. The orthonormal associated Legendre function of order `m` and degree `degree` at `x`.

A `float` form takes `float` arguments and returns the `float` types.

### `ringWeights(Grid rings)`

It gives the rings and the weights for any of the four grid families. You need it when you want to see or reuse the rings that a transform uses.

**Inputs:** `rings`: the grid; its longitudes field is ignored.

**Result:** `Rings`. The cosines of the colatitudes, from north to south, and the weights. The weights add up to 2.

The `float` form is `ringWeightsF32` and returns the `float` types.

### `coefficientIndex(int top, int l, int m)`

It tells where the coefficient of one degree and one order sits in the coefficient array. You need it to read or write a single coefficient.

**Inputs:** `top`: the top degree; `l`: the degree; `m`: the order.

**Result:** `long`. The index in the array. The array holds `(top+1)*(top+2)/2` items. Order zero comes first (degrees 0 to `top`), then order 1, and so on.

The `float` form is `coefficientIndexF32` and returns the `float` types.

### `gridScratchLen(Grid grid, int top)`

It tells how many work slots a transform needs for a given grid and top degree. Call it before you make the scratch buffer. It is a method of `Grid`.

**Inputs:** `grid`: the ring grid; `top`: the top degree.

**Result:** `long`. The number of real slots, `2*rings + top+1 + 2*n + 4*next_power_of_two(2*n-1)`, where `n` is the number of longitudes. The same number serves for all transforms, with or without uncertainty.

The `float` form is `gridScratchLenF32` and returns the `float` types.

### `synthesisAt(double[] coefficients, int top, double longitude, double cosine)`

It gives the value of the map at one point on the sphere, from the coefficients. You need it for a single location. For a whole grid use `synthesis`.

**Inputs:** `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree; `longitude`: the longitude in radians; `cosine`: the cosine of the colatitude, dimensionless.

**Result:** `double`. The real value `a_l0 Y_l0 + 2 Re(a_lm Y_lm)`, summed over all degrees and the positive orders.

A `float` form takes `float` arguments and returns the `float` types.

### `synthesis(double[] coefficients, int top, Grid grid)`

It builds a map from coefficients on a ring grid. You need it to see the sky or the field that your coefficients describe.

**Inputs:** `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree; `grid`: the ring grid.

**Result:** `double[]`. The real map, ring by ring from the north. Ring sample `j` has the longitude `2 pi j / longitudes`.

A `float` form takes `float` arguments and returns the `float` types.

### `analysis(double[] map, Grid grid, int top)`

It finds the coefficients of a map that you measured on a ring grid. You need it to learn which wave patterns the map holds.

**Inputs:** `map`: the map values; `grid`: the ring grid; `top`: the top degree.

**Result:** `double[]`. The complex coefficients for orders `m >= 0` in the order of [`coefficient_index`](#coefficient_index).

A `float` form takes `float` arguments and returns the `float` types.

### `synthesisU(double[] coefficients, double[] stdDev, int top, Grid grid)`

It builds the map like `synthesis` and also gives the uncertainty of each map value. You need it when your coefficients have known errors.

**Inputs:** `coefficients`: the complex coefficients as interleaved real and imaginary values; `stdDev`: one standard uncertainty for all values, or one for each value; `top`: the top degree; `grid`: the ring grid.

**Result:** `Uncertain`. The map, with the same bits as [`synthesis`](#synthesis), and the standard uncertainty of each map value.

A `float` form takes `float` arguments and returns the `float` types.

### `analysisU(double[] map, double[] stdDev, Grid grid, int top)`

It finds the coefficients like `analysis` and also gives the uncertainty of each one. You need it when your map values have known errors.

**Inputs:** `map`: the map values; `stdDev`: one standard uncertainty for all values, or one for each value; `grid`: the ring grid; `top`: the top degree.

**Result:** `Uncertain`. The coefficients, with the same bits as [`analysis`](#analysis), and for each one the variance of the real part, the variance of the imaginary part and their covariance.

A `float` form takes `float` arguments and returns the `float` types.

### `wignerD(int l, double beta)`

It gives the table of numbers that says how the patterns of one degree mix when you tilt the sphere. You need it to build a rotation of your own.

**Inputs:** `l`: the degree; `beta`: the angle in radians.

**Result:** `double[]`. The matrix `d^l_ab(beta)` in row order, with both orders `a` and `b` from `-l` to `l`. Each row has unit norm.

A `float` form takes `float` arguments and returns the `float` types.

### `rotate(double[] coefficients, int top, double alpha, double beta, double gamma)`

It turns a whole sky to a new orientation. You need it when you move from one coordinate frame to another, for example from the frame of the Earth to the frame of the sky.

**Inputs:** `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree; `alpha`: the first Euler angle in radians; `beta`: the angle in radians; `gamma`: the third Euler angle in radians.

**Result:** `double[]`. The coefficients of the rotated map, written over the input.

A `float` form takes `float` arguments and returns the `float` types.

### `rotateU(double[] coefficients, double[] stdDev, int top, double alpha, double beta, double gamma)`

It rotates like `rotate` and also gives the uncertainty of each rotated coefficient. You need it when your coefficients have errors.

**Inputs:** `coefficients`: the complex coefficients as interleaved real and imaginary values; `stdDev`: one standard uncertainty for all values, or one for each value; `top`: the top degree; `alpha`: the first Euler angle in radians; `beta`: the angle in radians; `gamma`: the third Euler angle in radians.

**Result:** `Uncertain`. The rotated coefficients, with the same bits as [`rotate`](#rotate), and for each the variance of its real part, the variance of its imaginary part and the covariance.

A `float` form takes `float` arguments and returns the `float` types.

### `powerSpectrum(double[] coefficients, int top)`

It finds how strong the map is at each size of pattern. You need it to summarize a map in one curve, as is common for the sky.

**Inputs:** `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree.

**Result:** `double[]`. `out[l]` is `C_l = (|a_l0|^2 + 2 sum over m>0 of |a_lm|^2) / (2*l+1)`, the mean squared coefficient of degree `l`.

A `float` form takes `float` arguments and returns the `float` types.

### `powerSpectrumU(double[] coefficients, double[] stdDev, int top)`

It finds the power spectrum like `power_spectrum`, and also gives its uncertainty and the bias that noise adds. You need it when you measure a sky with noise.

**Inputs:** `coefficients`: the complex coefficients as interleaved real and imaginary values; `stdDev`: one standard uncertainty for all values, or one for each value; `top`: the top degree.

**Result:** `PowerSpectrum`. The power, its standard uncertainty by the first derivative, and the noise bias, for each degree.

A `float` form takes `float` arguments and returns the `float` types.

### `spinColumn(int spin, int m, double theta, int count)`

It gives the spin-weighted patterns of one order for many degrees at once. You need it to build a transform of your own for fields with spin.

**Inputs:** `spin`: the spin weight, from -2 through 2; `m`: the order; `theta`: the colatitude in radians; `count`: the number of items or rings.

**Result:** `double[]`. `out[i]` is the value for the degree `max(|m|, |spin|) + i`, without the factor `e^(i m phi)`.

A `float` form takes `float` arguments and returns the `float` types.

### `spinValue(int spin, int m, int degree, double theta)`

It gives one value of the spin-weighted pattern of one degree and order. You need it to check one pattern of a field with spin.

**Inputs:** `spin`: the spin weight, from -2 through 2; `m`: the order; `degree`: the degree; `theta`: the colatitude in radians.

**Result:** `double`. The value without the factor `e^(i m phi)`.

A `float` form takes `float` arguments and returns the `float` types.

### `equalAreaRings(int nSide)`

It lists the rings of the equal-area pixel grid. For each ring it gives the cosine of the colatitude, the number of pixels and the first longitude. You need it to place the pixels.

**Inputs:** `nSide`: the n_side of the equal-area grid, from 1 through 4096.

**Result:** `double[]`. Three values for each ring, from the north: the cosine of the colatitude of its pixel centres, the number of pixels, and the first longitude in radians.

The `float` form is `equalAreaRingsF32` and returns the `float` types.

### `spinScratchLen(int top)`

It tells how many work slots the spin transforms need. Call it before you make the scratch buffer.

**Inputs:** `top`: the top degree.

**Result:** `long`. `5 * top + 3`.

The `float` form is `spinScratchLenF32` and returns the `float` types.

### `equalAreaPixels(int nSide)`

It gives the number of pixels of the equal-area grid. You need it to make a map buffer of the right size.

**Inputs:** `nSide`: the n_side of the equal-area grid, from 1 through 4096.

**Result:** `long`. `12 * n_side^2`.

The `float` form is `equalAreaPixelsF32` and returns the `float` types.

### `spinCoefficientIndex(int top, int l, int m)`

It tells where the coefficient of one degree and order sits in the coefficient array of a spin field. You need it to read or write one coefficient.

**Inputs:** `top`: the top degree; `l`: the degree; `m`: the order.

**Result:** `long`. The index in an array of `(top+1)^2` items. Orders run from `-top` to `top`, and the degrees rise inside each order.

The `float` form is `spinCoefficientIndexF32` and returns the `float` types.

### `spinSynthesis(int spin, double[] coefficients, int top, int nSide)`

It builds a map of a field with spin on the equal-area grid from its coefficients. You need it to see the field that your coefficients describe.

**Inputs:** `spin`: the spin weight, from -2 through 2; `coefficients`: the complex coefficients as interleaved real and imaginary values; `top`: the top degree; `nSide`: the n_side of the equal-area grid, from 1 through 4096.

**Result:** `double[]`. The complex map, ring by ring from the north, each ring from its first longitude eastward.

A `float` form takes `float` arguments and returns the `float` types.

### `spinAnalysis(int spin, double[] map, int nSide, int top)`

It finds the coefficients of a field with spin that you measured on the equal-area grid. You need it to see which patterns the field holds.

**Inputs:** `spin`: the spin weight, from -2 through 2; `map`: the map values; `nSide`: the n_side of the equal-area grid, from 1 through 4096; `top`: the top degree.

**Result:** `double[]`. The complex coefficients. Coefficients of a degree below `|spin|` are set to zero.

A `float` form takes `float` arguments and returns the `float` types.

### `spinAnalysisRefined(int spin, double[] map, int nSide, int top, int iterations)`

It finds the coefficients like `spin_analysis` and then repeats the analysis on the part that is left over, to make the error smaller. You need it when the plain analysis is not accurate enough.

**Inputs:** `spin`: the spin weight, from -2 through 2; `map`: the map values; `nSide`: the n_side of the equal-area grid, from 1 through 4096; `top`: the top degree; `iterations`: the number of residual corrections.

**Result:** `double[]`. The coefficients after the repeats.

A `float` form takes `float` arguments and returns the `float` types.

### `spinSynthesisU(int spin, double[] coefficients, double[] stdDev, int top, int nSide)`

It builds the spin map like `spin_synthesis` and also gives the variance of each pixel. You need it when your coefficients have errors.

**Inputs:** `spin`: the spin weight, from -2 through 2; `coefficients`: the complex coefficients as interleaved real and imaginary values; `stdDev`: one standard uncertainty for all values, or one for each value; `top`: the top degree; `nSide`: the n_side of the equal-area grid, from 1 through 4096.

**Result:** `Uncertain`. The map with the same bits as [`spin_synthesis`](#spin_synthesis), and for each pixel the variance of the real part, of the imaginary part and their covariance.

A `float` form takes `float` arguments and returns the `float` types.

### `spinAnalysisU(int spin, double[] map, double[] stdDev, int nSide, int top)`

It finds the spin coefficients like `spin_analysis` and also gives the variance of each one. You need it when the pixels of your map have errors.

**Inputs:** `spin`: the spin weight, from -2 through 2; `map`: the map values; `stdDev`: one standard uncertainty for all values, or one for each value; `nSide`: the n_side of the equal-area grid, from 1 through 4096; `top`: the top degree.

**Result:** `Uncertain`. The coefficients with the same bits as [`spin_analysis`](#spin_analysis), and for each one the variance of the real part, of the imaginary part and their covariance.

A `float` form takes `float` arguments and returns the `float` types.

### `polar(double re, double im, double[] variance)`

It turns a complex number and its uncertainty into a size and an angle, each with its own uncertainty. You need it when you want the amplitude and the phase of one coefficient.

**Inputs:** `re`: the real part; `im`: the imaginary part; `variance`: the variance of the real part, of the imaginary part and their covariance.

**Result:** `PolarResult`. A `Polar` value: the amplitude, its standard uncertainty, the phase in radians from `-pi` to `pi`, and its standard uncertainty in radians.

A `float` form takes `float` arguments and returns the `float` types.

### `vectorSynthesis(double[] gradient, double[] curl, int top, double radius, int nSide)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `Wind`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `gradientField(double[] coefficients, int top, double radius, int nSide)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `Wind`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `vectorAnalysis(double[] north, double[] east, int nSide, int top, double radius, int iterations)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `VectorCoefficients`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `divergence(double[] north, double[] east, int nSide, int top, double radius, int iterations)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `verticalCurl(double[] north, double[] east, int nSide, int top, double radius, int iterations)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `laplacian(double[] coefficients, int top, double radius)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `laplacianU(double[] coefficients, double[] stdDev, int top, double radius)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `Uncertain`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `inverseLaplacian(double[] coefficients, int top, double radius)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `inverseLaplacianU(double[] coefficients, double[] stdDev, int top, double radius)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `Uncertain`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `gaussianSmooth(double[] coefficients, int top, double radius, double sigma)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `gaussianSmoothU(double[] coefficients, double[] stdDev, int top, double radius, double sigma)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `Uncertain`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `wigner3j(int j1, int j2, int j3, int m1, int m2, int m3)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `wigner3jRange(int j1, int j2, int m1, int m2)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `int[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `wigner3jAll(int j1, int j2, int m1, int m2)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `Wigner3jFamily`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `clebschGordan(int j1, int m1, int j2, int m2, int j, int m)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `gaunt(int l1, int l2, int l3, int m1, int m2, int m3)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `maskCoupling(double[] w, int top)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `binMatrix(double[] m, int top, int[] edges)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `binSpectrum(double[] c, int[] edges)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `decoupleWorkLen(int n)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `long`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `decouple(double[] k, int n, double[] c)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `decoupleU(double[] k, int n, double[] c, double[] stdDev)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `Uncertain`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `apodisedCap(double theta, double radius, double width)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `apodisedCapWorkLen(int top)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `long`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `apodisedCapSpectrum(double radius, double width, int top)`

**Inputs:** as the signature; arrays of complex values hold interleaved real and imaginary numbers. **Result:** `double[]`. A wrong argument throws `ShtException` that names it. The `float` form takes `float` arrays (an `F32` suffix where all inputs are integers).

### `vectorWorkLen(int top, int nSide)`

**Inputs:** the top degree and the pixel side count. **Result:** `long`, the number of complex work items. The `float` form is `vectorWorkLenF32`.

## Release notes

- 0.1.0: first Java binding. It covers every function of the C library in `double` and `float`.

More: [ricemath-sht on GitHub](https://github.com/ricemath/ricemath-sht/tree/main/java) .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
