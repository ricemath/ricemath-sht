# ricemath-sht for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

This library turns a map on a sphere, such as a map of the sky or of the Earth, into a short list of smooth wave patterns, and turns the patterns back into a map. It can also turn the patterns, measure their power, work with spin fields, and carry measurement errors through each step. The package `sht` is a pure Go port of every function of the Rust crate. For the long explanation of the words, see [functions.md](pages/functions.md).

## Install

- Module path: `ricemath.com/sht`. Package name: `sht`.
- Go 1.24 or newer. The package uses the Go standard library only.
- Use it from a clone of the repository. Add a `replace` line to your `go.mod`:

```text
require ricemath.com/sht v0.1.0
replace ricemath.com/sht => ../ricemath-sht/go
```

## Quick start

The first code part writes five Legendre values. The second part shows a refused input. Both parts are kept equal to `go/example_test.go` by a Go test.

```go
out := make([]float64, 5)
if err := sht.LegendreColumn(0, 0.0, out); err != nil {
	fmt.Println("error:", err)
	return
}
for i := 0; i < len(out); i += 2 {
	fmt.Printf("degree %d: %.10g\n", i, out[i])
}
```

```go
out := make([]float64, 4)
err := sht.LegendreColumn(0, 2.0, out)
fmt.Println("invalid input:", errors.Is(err, sht.ErrInvalidInput))
var bad *sht.InvalidInputError
if errors.As(err, &bad) {
	fmt.Println("argument:", bad.Name)
	fmt.Println("text:", err)
}
```

<!-- expected output of go/example_test.go -->

```text
degree 0: 0.2820947918
degree 2: -0.3153915653
degree 4: 0.3173566407
invalid input: true
argument: cosine
text: cosine: must be finite and in [-1, 1]
```

## Functions

Each Go function has the name of the Rust function in CamelCase. All functions return an `error` and write their results into slices that you give. All angles are in radians. All values have no unit unless the table says so. A function that gets bad input leaves its output unchanged.

| Rust name | Go name | Use |
| --- | --- | --- |
| `legendre_column` | `LegendreColumn` | Legendre functions of one order |
| `legendre_value` | `LegendreValue` | One Legendre function |
| `gauss_legendre_rings` | `GaussLegendreRings` | Gauss-Legendre cosines and weights |
| `ring_weights` | `RingWeights` | Cosines and weights of any ring family |
| `polar` | `NewPolar` | Amplitude and phase with uncertainties |
| `coefficient_index` | `CoefficientIndex` | Place of one coefficient |
| `Grid::scratch_len` | `Grid.ScratchLen` | Work buffer size of a transform |
| `synthesis` | `Synthesis` | Map from coefficients |
| `analysis` | `Analysis` | Coefficients from a map |
| `synthesis_at` | `SynthesisAt` | Map value at one point |
| `synthesis_u` | `SynthesisU` | Synthesis with uncertainty |
| `analysis_u` | `AnalysisU` | Analysis with uncertainty |
| `wigner_d` | `WignerD` | Wigner d matrix |
| `rotate` | `Rotate` | Rotate the coefficients |
| `rotate_u` | `RotateU` | Rotation with uncertainty |
| `power_spectrum` | `PowerSpectrum` | Power of each degree |
| `power_spectrum_u` | `PowerSpectrumU` | Power with uncertainty |
| `spin_column` | `SpinColumn` | Spin functions of one order |
| `spin_value` | `SpinValue` | One spin function |
| `equal_area_rings` | `EqualAreaRings` | Cosines of the equal-area rings |
| `equal_area_pixels` | `EqualAreaPixels` | Pixel count of the equal-area grid |
| `spin_scratch_len` | `SpinScratchLen` | Work buffer size of spin transforms |
| `spin_coefficient_index` | `SpinCoefficientIndex` | Place of one spin coefficient |
| `spin_synthesis` | `SpinSynthesis` | Spin map from coefficients |
| `spin_analysis` | `SpinAnalysis` | Spin coefficients from a map |
| `spin_analysis_refined` | `SpinAnalysisRefined` | Analysis with refinement steps |
| `spin_synthesis_u` | `SpinSynthesisU` | Spin synthesis with uncertainty |
| `spin_analysis_u` | `SpinAnalysisU` | Spin analysis with uncertainty |

Types: `Float` (the type set of `float32` and `float64`), `Complex[T]` (made by `NewComplex`), `ComplexVariance[T]`, `Polar[T]`, `Grid`, `Rings` (made by `NewGaussLegendre`, `NewClenshawCurtis`, `NewFejer`, `NewDriscollHealy`), `RefineBuffers[T]`, and the constant `MaxDegree`.

### `LegendreColumn`

**In plain words:** Writes the Legendre functions of one order `m` for the degrees `m`, `m+1`, and so on.

**Call:** `func LegendreColumn[T Float](m int, cosine T, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `int` | none | Order | 0 to 16384 |
| `cosine` | `T` | none | Cosine of the colatitude | finite, -1 to 1 |
| `out` | `[]T` | none | Result; `out[i]` is degree `m+i` | not empty; top degree at most 16384 |

**Result:** `out` holds the normalised functions with the Condon-Shortley sign.

**Errors:** `InvalidInputError` for `cosine`, `m` or `out` (fix the argument); `LengthError` for an empty `out` (give a longer slice).

**Example:**

```go
out := make([]float64, 5)
err := sht.LegendreColumn(0, 0.0, out)
// err is nil; out[0] is 0.2820947918 to 10 digits
```

**Method:** A stable recurrence in degree with a separate exponent.

### `LegendreValue`

**In plain words:** Gives one Legendre function for a degree.

**Call:** `func LegendreValue[T Float](m, degree int, x T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `int` | none | Order | 0 to degree |
| `degree` | `int` | none | Degree | at most 16384 |
| `x` | `T` | none | Cosine of the colatitude | finite, -1 to 1 |

**Result:** The function value.

**Errors:** `InvalidInputError` (fix the argument).

**Example:** `v, err := sht.LegendreValue(0, 2, 0.0)` gives about -0.3153915653.

**Method:** The recurrence of `LegendreColumn`.

### `GaussLegendreRings`

**In plain words:** Gives the cosines and the weights of Gauss-Legendre rings.

**Call:** `func GaussLegendreRings[T Float](cosines, weights []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cosines` | `[]T` | none | Result, north first | length 1 to 65535 |
| `weights` | `[]T` | none | Result, sum is 2 | same length as `cosines` |

**Result:** Both slices are filled.

**Errors:** `InvalidInputError` or `LengthError` (give two slices of equal, allowed length).

**Example:** With two elements, the cosines are about +0.5773502692 and -0.5773502692, and each weight is 1.

**Method:** Newton iteration on the roots of the Legendre polynomial.

### `RingWeights`

**In plain words:** Gives the cosines and the weights of one of four ring families.

**Call:** `func RingWeights[T Float](rings Rings, cosines []T, weights []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rings` | `Rings` | none | Family and count | count 1 to 65535; at least 2 for Clenshaw-Curtis |
| `cosines` | `[]T` | none | Result | length equals the count |
| `weights` | `[]T` | none | Result, sum is 2 | length equals the count |

**Result:** Both slices are filled, north first.

**Errors:** `InvalidInputError` for `rings`; `LengthError` for `cosines` or `weights`.

**Example:**

```go
cosines := make([]float64, 3)
weights := make([]float64, 3)
err := sht.RingWeights(sht.NewClenshawCurtis(3), cosines, weights)
// weights: 0.3333333333, 1.333333333, 0.3333333333
```

**Method:** Cosine sums of the quadrature rule; `O(n^2)` work.

### `NewPolar`

**In plain words:** Turns a complex value and its variances into an amplitude and a phase with standard uncertainties.

**Call:** `func NewPolar[T Float](value Complex[T], variance ComplexVariance[T]) (Polar[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | `Complex[T]` | unit of the data | The value | finite; not zero within its uncertainty |
| `variance` | `ComplexVariance[T]` | unit squared | Variances and covariance | finite; variances not negative |

**Result:** `Polar[T]` with `Amplitude`, `AmplitudeStdDev`, `Phase` (radians, -pi to pi) and `PhaseStdDev`.

**Errors:** `InvalidInputError` naming `value` or `variance` (give finite values with a clear signal).

**Example:** `p, err := sht.NewPolar(sht.NewComplex(3.0, 4.0), sht.ComplexVariance[float64]{Re: 0.01, Im: 0.01})` gives amplitude 5.

**Method:** First-order propagation of uncertainty.

### `CoefficientIndex`

**In plain words:** Tells where the coefficient of degree `l` and order `m` is in the array of a real map.

**Call:** `func CoefficientIndex(top int, l int, m int) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | `int` | none | Top degree | 0 to `MaxDegree` |
| `l` | `int` | none | Degree | 0 to `top` |
| `m` | `int` | none | Order | 0 to `l` |

**Result:** The index `m*(2*top+3-m)/2 + l - m`.

**Errors:** `InvalidInputError` naming `top`, `l` or `m`.

**Example:** `i, err := sht.CoefficientIndex(2, 1, 1)` gives 3.

**Method:** Order-first triangular storage.

### `Grid.ScratchLen`

**In plain words:** Tells how many work slots a transform on a grid needs.

**Call:** `func (g Grid) ScratchLen(top int) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `g` | `Grid` | none | Rings and longitudes | see `Synthesis` |
| `top` | `int` | none | Top degree | 0 to `MaxDegree` |

**Result:** The number of slots.

**Errors:** `InvalidInputError` naming `top` or `grid`.

**Example:** `n, err := grid.ScratchLen(8)`, then `scratch := make([]float64, n)`.

**Method:** A sum of the table sizes that the transform uses.

### `Synthesis`

**In plain words:** Builds a real map on a ring grid from its coefficients.

**Call:** `func Synthesis[T Float](coefficients []Complex[T], top int, grid Grid, mapValue []T, scratch []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | `[]Complex[T]` | unit of the map | Packed coefficients | length `(top+1)*(top+2)/2` |
| `top` | `int` | none | Top degree | 0 to `MaxDegree` |
| `grid` | `Grid` | none | Rings and longitudes | `top+1` Gauss or `2*(top+1)` other rings; at least `2*top+1` longitudes; counts at most 65535 |
| `mapValue` | `[]T` | unit of the map | Result, ring by ring | rings times longitudes |
| `scratch` | `[]T` | none | Work slots | at least `grid.ScratchLen(top)` |

**Result:** `mapValue` is filled.

**Errors:** `InvalidInputError` for `top` or `grid`; `LengthError` for a slice.

**Example:** Make `scratch` with `grid.ScratchLen(top)`, then call `sht.Synthesis(coefficients, top, grid, mapValue, scratch)`.

**Method:** Legendre sums for each ring and a fast Fourier transform for the longitudes.

### `Analysis`

**In plain words:** Finds the coefficients of a real map on a ring grid.

**Call:** `func Analysis[T Float](mapValue []T, grid Grid, top int, coefficients []Complex[T], scratch []T) error`

**Inputs:** As `Synthesis`; `mapValue` is the input and `coefficients` is the output.

**Result:** `coefficients` is filled.

**Errors:** As `Synthesis`.

**Example:** `err := sht.Analysis(mapValue, grid, top, coefficients, scratch)`.

**Method:** Weighted sums with the weights of the ring family.

### `SynthesisAt`

**In plain words:** Gives the map value at one point.

**Call:** `func SynthesisAt[T Float](coefficients []Complex[T], top int, longitude T, cosine T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | `[]Complex[T]` | unit of the map | Packed coefficients | length `(top+1)*(top+2)/2` |
| `top` | `int` | none | Top degree | 0 to `MaxDegree` |
| `longitude` | `T` | radians | Longitude | finite |
| `cosine` | `T` | none | Cosine of the colatitude | finite, -1 to 1 |

**Result:** The value of the map.

**Errors:** `InvalidInputError` or `LengthError`.

**Example:** `v, err := sht.SynthesisAt(coefficients, top, 0.5, 0.25)`.

**Method:** Direct sum over the orders.

### `SynthesisU`

**In plain words:** Like `Synthesis`, with the standard uncertainty of each sample.

**Call:** `func SynthesisU[T Float](coefficients []Complex[T], stdDev []T, top int, grid Grid, mapValue []T, uncertainty []T, scratch []T) error`

**Inputs:** As `Synthesis`, plus `stdDev` (standard deviation of each real number of the coefficients, length `2*count`) and the result `uncertainty` (length of `mapValue`).

**Result:** `mapValue` and `uncertainty` are filled.

**Errors:** As `Synthesis`; `InvalidInputError` for a negative or infinite deviation.

**Example:** `err := sht.SynthesisU(c, sd, top, grid, m, u, scratch)`.

**Method:** Exact propagation, because the transform is linear.

### `AnalysisU`

**In plain words:** Like `Analysis`, with uncertainties.

**Call:** `func AnalysisU[T Float](mapValue []T, stdDev []T, grid Grid, top int, coefficients []Complex[T], variance []ComplexVariance[T], scratch []T) error`

**Inputs:** As `Analysis`, plus `stdDev` (one per sample) and the result `variance` (one per coefficient).

**Result:** `coefficients` and `variance` are filled.

**Errors:** As `Analysis`.

**Example:** `err := sht.AnalysisU(m, sd, grid, top, c, v, scratch)`.

**Method:** Exact propagation, because the transform is linear.

### `WignerD`

**In plain words:** Gives the Wigner small-d matrix of one degree.

**Call:** `func WignerD[T Float](l int, beta T, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `int` | none | Degree | 0 to 1024 |
| `beta` | `T` | radians | Euler angle | finite |
| `out` | `[]T` | none | Result matrix | length `(2*l+1)^2` |

**Result:** `out` holds the matrix.

**Errors:** `InvalidInputError` or `LengthError`.

**Example:** `err := sht.WignerD(2, 0.5, make([]float64, 25))`.

**Method:** A recurrence in degree.

### `Rotate`

**In plain words:** Turns a sky, as if you looked from another direction.

**Call:** `func Rotate[T Float](coefficients []Complex[T], top int, alpha, beta, gamma T, scratch []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | `[]Complex[T]` | unit of the map | Packed coefficients; changed in place | length `(top+1)*(top+2)/2` |
| `top` | `int` | none | Top degree | 0 to `MaxDegree` |
| `alpha`, `beta`, `gamma` | `T` | radians | Euler angles | finite |
| `scratch` | `[]T` | none | Work slots | long enough for the degree |

**Result:** `coefficients` holds the rotated sky.

**Errors:** `InvalidInputError` or `LengthError`.

**Example:** `err := sht.Rotate(c, top, 0.1, 0.2, 0.3, scratch)`.

**Method:** Wigner d matrices for each degree.

### `RotateU`

**In plain words:** Like `Rotate`, with uncertainties.

**Call:** `func RotateU[T Float](coefficients []Complex[T], stdDev []T, top int, alpha, beta, gamma T, uncertainty []ComplexVariance[T], scratch []T) error`

**Inputs:** As `Rotate`, plus `stdDev` and the result `uncertainty`, one for each coefficient.

**Result:** `coefficients` and `uncertainty` are changed.

**Errors:** As `Rotate`.

**Example:** `err := sht.RotateU(c, sd, top, 0.1, 0.2, 0.3, unc, scratch)`.

**Method:** Exact propagation.

### `PowerSpectrum`

**In plain words:** Gives the power of each degree.

**Call:** `func PowerSpectrum[T Float](coefficients []Complex[T], top int, out []T) error`

**Inputs:** `coefficients` (packed, length `(top+1)*(top+2)/2`), `top` (0 to `MaxDegree`), `out` (length `top+1`, unit of the map squared).

**Result:** `out[l]` is the power of degree `l`.

**Errors:** `InvalidInputError` or `LengthError`.

**Example:** `err := sht.PowerSpectrum(c, top, make([]float64, top+1))`.

**Method:** The mean squared coefficient of each degree.

### `PowerSpectrumU`

**In plain words:** Like `PowerSpectrum`, with the uncertainty and the noise bias.

**Call:** `func PowerSpectrumU[T Float](coefficients []Complex[T], stdDev []T, top int, out, uncertainty, noiseBias []T) error`

**Inputs:** As `PowerSpectrum`, plus `stdDev`, and the results `uncertainty` and `noiseBias` (length `top+1` each).

**Result:** The three result slices are filled.

**Errors:** As `PowerSpectrum`.

**Example:** `err := sht.PowerSpectrumU(c, sd, top, out, unc, bias)`.

**Method:** Exact propagation.

### `SpinColumn`

**In plain words:** Writes the spin-weighted functions of one order for the degrees from `max(|m|, |spin|)`.

**Call:** `func SpinColumn[T Float](spin int32, m int32, theta T, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | `int32` | none | Spin | -2 to 2 |
| `m` | `int32` | none | Order | within the degree limit 4096 |
| `theta` | `T` | radians | Colatitude | finite, 0 to pi |
| `out` | `[]T` | none | Result | not empty; top degree at most 4096 |

**Result:** `out` is filled.

**Errors:** `InvalidInputError`; `LengthError` for an empty `out`.

**Example:**

```go
out := make([]float64, 3)
err := sht.SpinColumn(-2, -2, 0.75, out)
// out[0] is 0.0113526555 to 10 digits
```

**Method:** A scaled recurrence in degree.

### `SpinValue`

**In plain words:** Gives one spin-weighted function.

**Call:** `func SpinValue[T Float](spin int32, m int32, degree int, theta T) (T, error)`

**Inputs:** As `SpinColumn`, with a `degree` (at most 4096) in place of `out`.

**Result:** The value.

**Errors:** `InvalidInputError`.

**Example:** `v, err := sht.SpinValue(-2, -2, 2, 0.75)` gives about 0.0113526555.

**Method:** The recurrence of `SpinColumn`.

### `EqualAreaRings`

**In plain words:** Gives the cosines of the rings of the equal-area grid.

**Call:** `func EqualAreaRings[T Float](nSide int, out []T) error`

**Inputs:** `nSide` (grid size, 1 to 4096) and `out` (length `3*(4*nSide-1)`).

**Result:** For each of the `4*nSide-1` rings from the north, `out` holds the cosine of the colatitude, the number of pixels, and the first longitude in radians.

**Errors:** `InvalidInputError` or `LengthError`.

**Example:** `err := sht.EqualAreaRings(2, make([]float64, 21))`.

**Method:** The ring layout of the HEALPix grid.

### `EqualAreaPixels`

**In plain words:** Gives the number of pixels of the equal-area grid.

**Call:** `func EqualAreaPixels(nSide int) (int, error)`

**Inputs:** `nSide` (1 to 4096).

**Result:** `12*nSide*nSide`.

**Errors:** `InvalidInputError`.

**Example:** `n, err := sht.EqualAreaPixels(2)` gives 48.

**Method:** A formula.

### `SpinScratchLen`

**In plain words:** Tells how many work slots the spin transforms need.

**Call:** `func SpinScratchLen(top int) int`

**Inputs:** `top` (top degree).

**Result:** `5*top + 3`.

**Errors:** none.

**Example:** `sht.SpinScratchLen(8)` gives 43.

**Method:** A formula.

### `SpinCoefficientIndex`

**In plain words:** Tells where a spin coefficient is in the array.

**Call:** `func SpinCoefficientIndex(top int, l int, m int32) (int, error)`

**Inputs:** `top`, degree `l`, and order `m` (negative allowed, `|m|` at most `l`).

**Result:** The index. The array has `(top+1)^2` coefficients.

**Errors:** `InvalidInputError`.

**Example:** `i, err := sht.SpinCoefficientIndex(2, 1, -1)`.

**Method:** Order-first storage over all orders.

### `SpinSynthesis`

**In plain words:** Builds a spin map on the equal-area grid.

**Call:** `func SpinSynthesis[T Float](spin int32, coefficients []Complex[T], top int, nSide int, mapValue []Complex[T], scratch []T) error`

**Inputs:** `spin` (-2 to 2), `coefficients` (spin packing), `top`, `nSide`, the result `mapValue` (one value for each pixel) and `scratch` (at least `SpinScratchLen(top)`).

**Result:** `mapValue` is filled.

**Errors:** `InvalidInputError` or `LengthError`.

**Example:** `err := sht.SpinSynthesis(2, c, top, nSide, m, scratch)`.

**Method:** Spin Legendre sums for each ring and a Fourier transform.

### `SpinAnalysis`

**In plain words:** Finds the spin coefficients of a map.

**Call:** `func SpinAnalysis[T Float](spin int32, mapValue []Complex[T], nSide int, top int, coefficients []Complex[T], scratch []T) error`

**Inputs:** As `SpinSynthesis`, with the roles of map and coefficients exchanged.

**Result:** `coefficients` is filled.

**Errors:** `InvalidInputError` or `LengthError`.

**Example:** `err := sht.SpinAnalysis(2, m, nSide, top, c, scratch)`.

**Method:** Weighted sums with equal weights.

### `SpinAnalysisRefined`

**In plain words:** Like `SpinAnalysis`, and repeats the analysis on the residual to make the error smaller.

**Call:** `func SpinAnalysisRefined[T Float](spin int32, mapValue []Complex[T], nSide int, top int, iterations int, coefficients []Complex[T], buffers RefineBuffers[T]) error`

**Inputs:** As `SpinAnalysis`, plus `iterations` and `buffers` (`Residual`, `Delta`, `Scratch`).

**Result:** `coefficients` is filled.

**Errors:** `InvalidInputError` or `LengthError`.

**Example:** `err := sht.SpinAnalysisRefined(2, m, nSide, top, 3, c, buffers)`.

**Method:** Iterated analysis of the residual of a synthesis.

### `SpinSynthesisU`

**In plain words:** Like `SpinSynthesis`, with uncertainties.

**Call:** `func SpinSynthesisU[T Float](spin int32, coefficients []Complex[T], stdDev []T, top int, nSide int, mapValue []Complex[T], variance []ComplexVariance[T], scratch []T) error`

**Inputs:** As `SpinSynthesis`, plus `stdDev` and the result `variance`.

**Result:** `mapValue` and `variance` are filled.

**Errors:** As `SpinSynthesis`.

**Example:** `err := sht.SpinSynthesisU(2, c, sd, top, nSide, m, v, scratch)`.

**Method:** Exact propagation.

### `SpinAnalysisU`

**In plain words:** Like `SpinAnalysis`, with uncertainties.

**Call:** `func SpinAnalysisU[T Float](spin int32, mapValue []Complex[T], stdDev []T, nSide int, top int, coefficients []Complex[T], variance []ComplexVariance[T], scratch []T) error`

**Inputs:** As `SpinAnalysis`, plus `stdDev` and the result `variance`.

**Result:** `coefficients` and `variance` are filled.

**Errors:** As `SpinAnalysis`.

**Example:** `err := sht.SpinAnalysisU(2, m, sd, nSide, top, c, v, scratch)`.

**Method:** Exact propagation.

## Vector, masked-sky and 3j functions

These functions port the Rust functions of the same names. They use float64 inside; the result has the type `T`. The plain call comes first. Every function is in the Go module; none is left out.

### `Wigner3j`

**In plain words:** Gives the Wigner 3j symbol (j1 j2 j3; m1 m2 m3).

**Call:** `func Wigner3j[T Float](j1, j2, j3, m1, m2, m3 int) (T, error)`

**Inputs:** `j1`, `j2` up to 1023, `j3` up to 2046, orders with |m| <= j.

**Result:** One value of T. A forbidden combination gives 0.

**Errors:** `InvalidInputError` naming `j1`, `j2`, `j3`, `m1`, `m2` or `m3`.

**Example:** `Wigner3j[float64](1, 1, 0, 0, 0, 0)` gives -0.5773502692 (see `ExampleWigner3j`).

### `Wigner3jRange`

**In plain words:** Gives the smallest j3 and the number of j3 values of one family.

**Call:** `func Wigner3jRange(j1, j2, m1, m2 int) (j3Min, count int, err error)`

**Inputs:** `j1`, `j2` up to 1023, `|m1| <= j1`, `|m2| <= j2`.

**Result:** The smallest j3 and the count.

**Errors:** `InvalidInputError` naming `j1`, `j2`, `m1` or `m2`.

**Example:** `Wigner3jRange(1, 1, 0, 0)` gives 0 and 3.

### `Wigner3jAll`

**In plain words:** Fills `out[i]` with the symbol (j1 j2 j3; m1 m2 -m1-m2) for j3 = j3Min + i.

**Call:** `func Wigner3jAll[T Float](j1, j2, m1, m2 int, out []T) (int, error)`

**Inputs:** `out` has exactly `count` values from `Wigner3jRange`.

**Result:** The smallest j3.

**Errors:** `InvalidInputError` as `Wigner3jRange`; `LengthError` naming `out`.

**Example:** `Wigner3jAll(1, 1, 0, 0, out)` with 3 values gives j3Min 0.

### `ClebschGordan`

**In plain words:** Gives the Clebsch-Gordan coefficient of the coupling of j1 and j2 to j.

**Call:** `func ClebschGordan[T Float](j1, m1, j2, m2, j, m int) (T, error)`

**Inputs:** `j1`, `j2` up to 1023, `j` up to 2046, |m| <= j for each.

**Result:** One value of T. A forbidden combination gives 0.

**Errors:** `InvalidInputError` naming `j1`, `j2`, `j`, `m1`, `m2` or `m`.

**Example:** `ClebschGordan[float64](1, 0, 1, 0, 0, 0)` gives -0.5773502692.

### `Gaunt`

**In plain words:** Gives the integral of the product of three spherical harmonics (no conjugate).

**Call:** `func Gaunt[T Float](l1, l2, l3, m1, m2, m3 int) (T, error)`

**Inputs:** `l1`, `l2` up to 1023, `l3` up to 2046, |m| <= l for each.

**Result:** One value of T. An odd l1+l2+l3 gives 0.

**Errors:** `InvalidInputError` naming `l1`, `l2`, `l3`, `m1`, `m2` or `m3`.

**Example:** `Gaunt[float64](0, 0, 0, 0, 0, 0)` gives 0.2820947918 (see `ExampleWigner3j`).

### `MaskCoupling`

**In plain words:** Fills the coupling matrix of a mask with the mask spectrum `w`.

**Call:** `func MaskCoupling[T Float](w []T, top int, out []T) error`

**Inputs:** `w` not empty, finite, not negative; `top` up to 1023; `out` has (top+1)^2 values.

**Result:** `out[l1*(top+1)+l2]`.

**Errors:** `InvalidInputError` naming `top` or `w`; `LengthError` naming `out`.

**Example:** With `w = {4π}` the matrix is the unit matrix.

### `BinMatrix`

**In plain words:** Bins the coupling matrix by the mean over rows and the sum over columns of each bin.

**Call:** `func BinMatrix[T Float](m []T, top int, edges []int, out []T) error`

**Inputs:** `m` has (top+1)^2 values; `edges` rise strictly; the last edge is at most top+1.

**Result:** `out[b*nb+c]` with nb = len(edges)-1.

**Errors:** `InvalidInputError` naming `top` or `edges`; `LengthError` naming `m` or `out`.

**Example:** Edges `{0, 4}` on a 4 by 4 matrix give one value, the sum divided by 4.

### `BinSpectrum`

**In plain words:** Gives the mean of a spectrum in each bin.

**Call:** `func BinSpectrum[T Float](c []T, edges []int, out []T) error`

**Inputs:** `edges` rise strictly; the last edge is at most len(c).

**Result:** One value for each bin.

**Errors:** `InvalidInputError` naming `edges`; `LengthError` naming `out`.

**Example:** `{1, 2, 3, 6}` with edges `{0, 2, 4}` gives `[1.5 4.5]` (see `ExampleApodisedCap`).

### `DecoupleWorkLen`

**In plain words:** Gives the work length of `Decouple`: 2 n^2.

**Call:** `func DecoupleWorkLen(n int) int`

**Inputs:** `n >= 0`.

**Result:** An int.

**Errors:** None.

**Example:** `DecoupleWorkLen(3)` is 18.

### `Decouple`

**In plain words:** Solves the binned coupling matrix `k` for the sky spectrum from the measured spectrum `c`.

**Call:** `func Decouple[T Float](k []T, n int, c []T, work []float64, out []T) error`

**Inputs:** `n >= 1`; `k` has n^2 finite values; `c` and `out` have n values; `work` has `DecoupleWorkLen(n)` values.

**Result:** `out` has the decoupled spectrum.

**Errors:** `InvalidInputError` naming `n` or `k` (a matrix that cannot be solved: use wider bins); `LengthError` naming `c`, `out`, `k` or `work`.

**Example:** With the unit matrix `out` equals `c`.

### `DecoupleU`

**In plain words:** Is `Decouple` with the exact linear uncertainty.

**Call:** `func DecoupleU[T Float](k []T, n int, c, stdDev []T, work []float64, out, uncertainty []T) error`

**Inputs:** As `Decouple`; `stdDev` has n values, finite and not negative.

**Result:** `out` and `uncertainty`, the standard uncertainty of each value.

**Errors:** As `Decouple`; `InvalidInputError` naming `std_dev`; `LengthError` naming `std_dev` or `uncertainty`.

**Example:** A zero `stdDev` gives a zero `uncertainty`.

### `ApodisedCap`

**In plain words:** Gives the value of a cap mask at an angle: 1 inside, 0 outside, a raised-cosine taper in the last `width`.

**Call:** `func ApodisedCap[T Float](theta, radius, width T) (T, error)`

**Inputs:** `theta` in [0, π]; `radius` in (0, π]; `width` in [0, radius]; radians.

**Result:** A value from 0 to 1.

**Errors:** `InvalidInputError` naming `theta`, `radius` or `width`.

**Example:** `ApodisedCap(0.2, 1.0, 0.5)` gives 1 (see `ExampleApodisedCap`).

### `ApodisedCapWorkLen`

**In plain words:** Gives the work length of `ApodisedCapSpectrum`.

**Call:** `func ApodisedCapWorkLen(top int) int`

**Inputs:** `top >= 0`.

**Result:** An int.

**Errors:** None.

**Example:** `ApodisedCapWorkLen(0)` is 66.

### `ApodisedCapSpectrum`

**In plain words:** Fills `out[l]` with the spectrum W(l) of the cap mask.

**Call:** `func ApodisedCapSpectrum[T Float](radius, width T, top int, work []float64, out []T) error`

**Inputs:** `top` up to 2046; `out` has top+1 values; `work` has `ApodisedCapWorkLen(top)` values.

**Result:** `out[l]` for l = 0 to top.

**Errors:** `InvalidInputError` naming `top`, `radius` or `width`; `LengthError` naming `out` or `work`.

**Example:** With radius π and width 0 the mask is 1 and W(0) is 4π.

### `VectorWorkLen`

**In plain words:** Gives the length of `VectorBuffers.Work`.

**Call:** `func VectorWorkLen(top, nSide int) int`

**Inputs:** `top >= 0`, `nSide >= 1`.

**Result:** An int.

**Errors:** None.

**Example:** `VectorWorkLen(1, 1)` is 32.

### `VectorSynthesis`

**In plain words:** Makes a wind map from the coefficients of a gradient part S and a curl part T.

**Call:** `func VectorSynthesis[T Float](gradient, curl []Complex[T], top int, radius T, nSide int, north, east []T, buffers VectorBuffers[T]) error`

**Inputs:** `top` up to 4096; `radius` finite and positive; `nSide` 1 to 4096; order 0 has no imaginary part; maps have 12 nSide^2 values.

**Result:** `north` and `east`, in the unit of a coefficient divided by the unit of `radius`.

**Errors:** `InvalidInputError` naming `top`, `radius`, `n_side`, `gradient` or `curl`; `LengthError` naming `gradient`, `curl`, `north`, `east`, `work` or `scratch`.

**Example:** Give zero `curl` to get a pure gradient field.

### `GradientField`

**In plain words:** Makes the gradient of a scalar field on a sphere.

**Call:** `func GradientField[T Float](coefficients []Complex[T], top int, radius T, nSide int, north, east []T, buffers VectorBuffers[T]) error`

**Inputs:** As `VectorSynthesis`.

**Result:** `north` and `east`.

**Errors:** As `VectorSynthesis`, naming `gradient` for the coefficients.

**Example:** `GradientField` of a constant field is zero.

### `VectorAnalysis`

**In plain words:** Splits a wind map into the coefficients of a gradient part and a curl part.

**Call:** `func VectorAnalysis[T Float](wind Wind[T], nSide, top int, radius T, iterations int, gradient, curl []Complex[T], buffers VectorBuffers[T]) error`

**Inputs:** Maps finite, 12 nSide^2 values; `gradient` and `curl` have (top+1)(top+2)/2 values; `iterations` repeats refine the result.

**Result:** `gradient` and `curl`.

**Errors:** As `VectorSynthesis`; `InvalidInputError` naming `north` for a value that is not finite.

**Example:** `VectorAnalysis` of `VectorSynthesis` gives the coefficients back.

### `Divergence`

**In plain words:** Gives the coefficients of the divergence of a wind map.

**Call:** `func Divergence[T Float](wind Wind[T], nSide, top int, radius T, iterations int, out []Complex[T], buffers VectorBuffers[T]) error`

**Inputs:** As `VectorAnalysis`.

**Result:** `out`, in the unit of the wind divided by the unit of `radius`.

**Errors:** As `VectorAnalysis`.

**Example:** The divergence of a pure curl field is near zero.

### `VerticalCurl`

**In plain words:** Gives the coefficients of the vertical curl of a wind map.

**Call:** `func VerticalCurl[T Float](wind Wind[T], nSide, top int, radius T, iterations int, out []Complex[T], buffers VectorBuffers[T]) error`

**Inputs:** As `VectorAnalysis`.

**Result:** `out`.

**Errors:** As `VectorAnalysis`.

**Example:** Solid-body rotation with rate ω gives 2 ω cos(θ).

### `Laplacian`

**In plain words:** Multiplies each coefficient of degree l by -l(l+1)/radius^2, in place.

**Call:** `func Laplacian[T Float](coefficients []Complex[T], top int, radius T) error`

**Inputs:** `top` up to 4096; `radius` finite and positive; `coefficients` has (top+1)(top+2)/2 values.

**Result:** `coefficients` changed.

**Errors:** `InvalidInputError` naming `top`, `radius` or `coefficients`; `LengthError` naming `coefficients`.

**Example:** A coefficient 1 of degree 2 and radius 1 becomes -6.

### `InverseLaplacian`

**In plain words:** Undoes `Laplacian`; degree 0 becomes zero.

**Call:** `func InverseLaplacian[T Float](coefficients []Complex[T], top int, radius T) error`

**Inputs:** As `Laplacian`.

**Result:** `coefficients` changed.

**Errors:** As `Laplacian`.

**Example:** A coefficient -6 of degree 2 and radius 1 becomes 1.

### `GaussianSmooth`

**In plain words:** Multiplies each coefficient of degree l by exp(-l(l+1) sigma^2 / (2 radius^2)).

**Call:** `func GaussianSmooth[T Float](coefficients []Complex[T], top int, radius, sigma T) error`

**Inputs:** `sigma` finite and not negative, a length in the unit of `radius`; others as `Laplacian`.

**Result:** `coefficients` changed.

**Errors:** As `Laplacian`; `InvalidInputError` naming `sigma`.

**Example:** Degree 2, radius 1, sigma 0.5 gives the factor 0.4723665527 (see `ExampleGaussianSmooth`).

### `LaplacianU`

**In plain words:** Is `Laplacian` with uncertainty.

**Call:** `func LaplacianU[T Float](coefficients []Complex[T], stdDev []T, top int, radius T, uncertainty []ComplexVariance[T]) error`

**Inputs:** `stdDev` has 1 value or 2 values for each coefficient, finite and not negative; `uncertainty` has one entry for each coefficient.

**Result:** `coefficients` changed and the variances in `uncertainty`.

**Errors:** As `Laplacian`; `InvalidInputError` naming `std_dev`; `LengthError` naming `std_dev` or `uncertainty`.

**Example:** A deviation 0.5 at degree 2, radius 2 gives the variance 0.25 (-6/4)^2.

### `InverseLaplacianU`

**In plain words:** Is `InverseLaplacian` with uncertainty.

**Call:** `func InverseLaplacianU[T Float](coefficients []Complex[T], stdDev []T, top int, radius T, uncertainty []ComplexVariance[T]) error`

**Inputs:** As `LaplacianU`.

**Result:** As `LaplacianU`.

**Errors:** As `LaplacianU`.

**Example:** Degree 0 has variance 0.

### `GaussianSmoothU`

**In plain words:** Is `GaussianSmooth` with uncertainty.

**Call:** `func GaussianSmoothU[T Float](coefficients []Complex[T], stdDev []T, top int, radius, sigma T, uncertainty []ComplexVariance[T]) error`

**Inputs:** As `LaplacianU`; `sigma` as `GaussianSmooth`.

**Result:** As `LaplacianU`.

**Errors:** As `LaplacianU`; `InvalidInputError` naming `sigma`.

**Example:** Sigma 0 leaves the values and the deviations unchanged.

## Errors

The Rust `Error` has four variants. Each has a sentinel for `errors.Is` and a type for `errors.As`.

| Rust variant | Sentinel | Type | Text of the Rust `Display` |
| --- | --- | --- | --- |
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError` | `<name>: <reason>` |
| `Length` | `ErrLength` | `*LengthError` | `<name>: length <found>, expected <expected>` |
| `Overflow` | `ErrOverflow` | `*OverflowError` | `<function>: the value does not fit` |
| `Write` | `ErrWrite` | `*WriteError` | `the writer reported an error` |

Use `errors.Is(err, sht.ErrLength)` to test the kind. Use `errors.As` to read the fields (`Name`, `Reason`, `Expected`, `Found`, `Function`).

## Number types

The functions accept `float32` and `float64` through the type set `Float`. `Complex[T]` holds a real part `Re` and an imaginary part `Im`.

## Accuracy

The Go functions take the steps of the Rust code. But the transcendental functions of Go's `math` are not the libm algorithms, and Go computes the `float32` ones in `float64`. So a Go result can differ from the Rust result in the last bits. The Go results are within the tolerance of each fixture row, with the same bounds as the Rust tests. They are not bit-identical to the Rust results.

A product that feeds a sum is written `T(x*y) + z`. The explicit conversion stops every architecture from fusing the product into an FMA (fused multiply-add), so the result does not depend on the processor.

## cgo package

Import path: `ricemath.com/sht/cgo` (package `shtcgo`).

The package is optional. It calls the Rust code itself through the C library of `capi/`, so a Go user who needs the exact Rust results can have them. It needs cgo and a C compiler. Build the static library first, from the root of the repository:

~~~sh
cargo build --release -p ricemath-sht-capi
~~~

The package links `target/release/libricemath_sht_capi.a`. With `CGO_ENABLED=0` only the package comment is built and the package has no function.

It gives each function of the table above that has a C function, with the name and the arguments of package `sht`. A function for `float32` has the suffix `F32`, for example `RingWeightsF32`. `Grid.ScratchLen` is the function `GridScratchLen`. The types (`Complex`, `ComplexVariance`, `Polar`, `Rings`, `Grid`, `RefineBuffers`) and the error types are those of package `sht`, so `errors.As` works the same way. A C status 1 or 4 is an `InvalidInputError`, 2 is a `LengthError` that has the name only, and 3 is an `OverflowError`. Status 5 is an `InternalError` of the cgo package.

A test of the package runs each row of `tests/fixtures/values.tsv` in both packages. The two results are within the limit of the fixture check, and differ from each other by at most twice that limit. For `float64`, 1280 of 1467 values have equal bits; for `float32`, all 1467 do.

Benchmark results of one run (`go test -bench . -benchtime 2000x ./cgo/`, Intel Xeon E5-2699 v4):

| Benchmark | ns/op |
| --- | --- |
| `BenchmarkRingWeightsGo` | 87.83 |
| `BenchmarkRingWeightsCgo` | 433.3 |
| `BenchmarkLegendreColumnGo` | 236.3 |
| `BenchmarkLegendreColumnCgo` | 366.0 |

Which package to choose: use package `sht` by default. It is as fast or faster for short calls, needs no C compiler, and builds for every target. Use the cgo package only when you need the results of the Rust code to the last bit, and accept the build of the static library and the cost of each call across the C boundary.

## Release notes

The port has the version of the Rust crate. Parts 1 to 6 of the Go rows are done (the library, the document, the example and the cgo package).

## Help

Read the doc comment of each function (`go doc`). For other questions, see https://justanyone.com.

## Technical notes

**Tests.** The Go tests replay the fixture files of `tests/fixtures/` and hold every result within the tolerance of its row. The Go steps of `tools/gate.sh` are:

- `gofumpt -l go` and `goimports -l go` print nothing
- `go build ./...` and `go vet ./...`
- `staticcheck ./...`
- `golangci-lint run ./...` with `go/.golangci.yml`
- `go test -race -count=1 ./...`
- cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x

The test `TestDocsGoHoldsTheExample` keeps the code and the output of the Quick start equal to `go/example_test.go`. The test `TestDocsGoNamesEveryFunction` checks that this page names every function.

**Status of the Go rows.**

| Part | Content | State |
| --- | --- | --- |
| 1 | Package base, errors, Legendre | done |
| 2 | Quadrature and uncertainty | done |
| 3 | Rotation and spin functions | done |
| 4 | Rings and transforms | done |
| 5 | This page, the example, the README line | done |
| 6 | cgo package | done |

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `legendre_value_u` | Not exported. The Go form comes with its own task. |
| `apodised_cap_u` | Not exported. The Go form comes with its own task. |
| `spin_value_u` | Not exported. The Go form comes with its own task. |
| `synthesis_at_u` | Not exported. The Go form comes with its own task. |

`bin_spectrum_u`: Not exported. The Go form comes with its own task.
