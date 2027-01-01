# pyrmathsht

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

Python 3.10 or later can call the ricemath-sht C library with this package.
It provides spherical harmonic transforms, ring weights, rotations, spin
transforms, angular power and uncertainty propagation. It has no Python dependency.
The licence is MIT OR Apache-2.0. Both licence texts are in the wheel.

## Install

From this repository, run:

```sh
python3 -m pip install --no-build-isolation --no-deps ./python
```

The source build needs Rust, Cargo and the locked libm crate in the local cache.
It builds offline. No package is downloaded. The wheel contains the native C
library. A wheel can be installed without Rust on the same platform:

```sh
python3 -m pip install --no-index --no-deps path/to/pyrmathsht-VERSION-PLATFORM.whl
```

To build a wheel without pip, use the backend from python/:

```sh
cd python
python3 -c 'import build_backend; print(build_backend.build_wheel("."))'
```

This row does not publish the package.

## Example

```python
import pyrmathsht as sht

print(sht.coefficient_index(top=2, l=2, m=1))
print(sht.synthesis([1 + 0j], top=0, grid=sht.Grid("gauss_legendre", 1, 1)))
```

Output:

```text
4
[0.28209479177387814]
```

## Number types

The same function name selects a form from its real arguments.
Python `float` values use f64. Their results keep the same bits.
An `int` or `fractions.Fraction` selects the ratio form when all real
scalar arguments have these types and the shared list permits that form.
A float beside them selects f64. Each integer must fit f64 without loss.
For example, `2**53 + 1` raises `ShtError` in a rounded ratio form.
`bool` is refused. A ratio denominator must be nonzero.
The ratio numerator and denominator must each fit signed 64 bits.

```python
from fractions import Fraction
import pyrmathsht as sht

print(sht.apodised_cap(0.75, 1.0, 0.5))
print(sht.apodised_cap(0, 1, 1))
print(sht.apodised_cap(Fraction(3, 4), Fraction(1), Fraction(1, 2)))
```

Output:

```text
0.5
1.0
0.5
```

If all real scalar arguments are `numpy.float32`, the function uses native
f32. Real input lists of `numpy.float32` select f32 when there is no real
scalar argument. The package does not import numpy. It has no numpy dependency.
Results are Python floats or complex values with the precision of the C form.
A finite value above the f32 range is an error when converted to f32.
For example, after the user imports numpy:

```python
import numpy as np
import pyrmathsht as sht

print(round(sht.legendre_value(0, 0, np.float32(0)), 6))
```

The output is `0.282095`.

Functions without real scalar arguments also have an explicit `_f32` ending.
This includes functions with complex lists, grids or covariance structures.
These forms use the same owned buffers as the plain binding. The C library
needs no allocation. For example:

```python
import pyrmathsht as sht

print(sht.gauss_legendre_rings_f32(1))
```

Output:

```text
[[0.0], [2.0]]
```

The shared list currently has no exact-result form. Its ratio forms return
rounded Python floats, lists or complex values. An exact-result form needs a
C result adapter that returns a `fractions.Fraction` without rounding.
A `-` in the shared list does not add a number form here.

The following functions have no ratio or integer form. Their current C buffers
carry floating values, complex values or structures, or they have no real input:
`legendre_column`, `mask_coupling`, `bin_matrix`, `bin_spectrum`, `decouple`,
`apodised_cap_spectrum`, `gauss_legendre_rings`, `ring_weights`, `wigner_d`,
`rotate`, `power_spectrum`, `spin_column`, `equal_area_rings`, `spin_synthesis`,
`spin_analysis`, `spin_analysis_refined`, `synthesis`, `analysis`, `polar`,
`vector_synthesis`, `gradient_field`, `wigner_3j`, `wigner_3j_all`,
`clebsch_gordan` and `gaunt`.
Index and work-size functions have no real input and keep their integer API.
The optional uncertainty forms keep their existing argument pattern.
Their C ABI has no ratio form. Integer real arguments are checked before f64
conversion. Their native f32 forms are available through the typed scalar or
real input list selection of the base function.

## Values and units

Calculations use the selected Rust number form. Functions return Python numbers and lists.
The package owns the buffers. It does not change input lists.
Angles are radians. Ring cosines and quadrature weights are dimensionless.
Real-map coefficients have nonnegative order, stored order first, then degree.
Order-zero coefficients must be real. Spin coefficients include signed orders.
Use the index functions to locate coefficients. Map values are ring first,
then longitude. Wigner matrices are flat, row first.
`Grid(rings, count, longitudes=0)` selects a ring family. The family names are
`gauss_legendre`, `clenshaw_curtis`, `fejer`, and `driscoll_healy`.
The zero default for longitudes is useful only for `ring_weights`.

## Uncertainty

The six sample functions accept `std_dev=None`. With no deviation, each function
returns the value list. With deviations, it returns a list of result lists.
Use one finite, nonnegative number for all input parts, or a list with one per
real sample. For complex input, use real and imaginary deviations interleaved.
The errors of different samples and of their real and imaginary parts are independent.
Order-zero imaginary uncertainties have no effect for real-map coefficients.

Linear transforms give exact variances. A real output has standard uncertainty
in the output unit. A complex output has `[var_real, var_imag, covariance]`
in squared output units. `polar` converts that triple to amplitude and phase
uncertainties by first derivatives. It rejects a value that is zero within its
uncertainty. `power_spectrum` uses first derivatives for uncertainty and gives
exact additive noise bias. It does not include cosmic variance.
The value part has the same bits with and without deviations. Zero deviations
give zero uncertainty. Each `_u` alias requires `std_dev` and follows Rust's
argument order. The optional form is the usual Python interface.

## Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `legendre_value_u` | Not exported. The Python form comes with its own task. |
| `apodised_cap_u` | Not exported. The Python form comes with its own task. |
| `spin_value_u` | Not exported. The Python form comes with its own task. |
| `synthesis_at_u` | Not exported. The Python form comes with its own task. |

## Errors

`ShtError` is a `ValueError`. Read `kind`, `name`, and `reason`:

```python
try:
    sht.legendre_value(m=5, degree=3, x=0.5)
except sht.ShtError as error:
    print(error.kind, error.name, error.reason)
```

`name` is the rejected Rust argument. `kind` is `invalid`, `length`,
`overflow`, `null`, or `internal`. `ShtOverflowError` is also an `OverflowError`.
Unsupported counts and degrees fail before large output buffers are allocated.

## Functions

Every function has type hints and a tested example in its docstring.
Counts replace caller-supplied output buffers. Work buffers are private.
There are no `next_` functions in this Rust crate.

| Function | Result |
|---|---|
| `gauss_legendre_rings(count)` | `[cosines, weights]` |
| `ring_weights(rings)` | `[cosines, weights]` for a `Grid` |
| `legendre_column(m, cosine, count)` | Values at degrees m through m+count-1 |
| `legendre_value(m, degree, x)` | One normalized Legendre value |
| `coefficient_index(top, l, m)` | Integer real-map coefficient index |
| `grid_scratch_len(grid, top)` | Integer work-slot count |
| `synthesis_at(coefficients, top, longitude, cosine)` | One real sample |
| `synthesis(coefficients, top, grid, std_dev=None)` | Map, or `[map, uncertainty]` |
| `analysis(map, grid, top, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `wigner_d(l, beta)` | Flat dimensionless Wigner matrix |
| `rotate(coefficients, top, alpha, beta, gamma, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `power_spectrum(coefficients, top, std_dev=None)` | Power, or `[power, uncertainty, noise_bias]` |
| `spin_column(spin, m, theta, count)` | Spin values from degree max(abs(m), abs(spin)) |
| `spin_value(spin, m, degree, theta)` | One spin value without longitude |
| `equal_area_rings(n_side)` | Flat triples: cosine, pixel count, first longitude |
| `equal_area_pixels(n_side)` | Integer pixel count |
| `spin_scratch_len(top)` | Integer work-slot count |
| `spin_coefficient_index(top, l, m)` | Integer signed-order coefficient index |
| `spin_synthesis(spin, coefficients, top, n_side, std_dev=None)` | Complex map, or `[map, variance]` |
| `spin_analysis(spin, map, n_side, top, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `spin_analysis_refined(spin, map, n_side, top, iterations)` | Coefficients after residual correction |
| `polar(value, variance)` | `[amplitude, amplitude_std_dev, phase, phase_std_dev]` |
| `synthesis_u(coefficients, std_dev, top, grid)` | Required-deviation alias |
| `analysis_u(map, std_dev, grid, top)` | Required-deviation alias |
| `rotate_u(coefficients, std_dev, top, alpha, beta, gamma)` | Required-deviation alias |
| `power_spectrum_u(coefficients, std_dev, top)` | Required-deviation alias |
| `spin_synthesis_u(spin, coefficients, std_dev, top, n_side)` | Required-deviation alias |
| `spin_analysis_u(spin, map, std_dev, n_side, top)` | Required-deviation alias |
| `vector_work_len(top, n_side)` | Integer complex work-slot count |
| `vector_synthesis(gradient, curl, top, radius, n_side)` | `[north, east]` maps |
| `gradient_field(coefficients, top, radius, n_side)` | `[north, east]` maps of the gradient |
| `vector_analysis(north, east, n_side, top, radius, iterations=0)` | `[gradient, curl]` coefficients |
| `divergence(north, east, n_side, top, radius, iterations=0)` | Divergence coefficients |
| `vertical_curl(north, east, n_side, top, radius, iterations=0)` | Vertical curl coefficients |
| `laplacian(coefficients, top, radius, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `inverse_laplacian(coefficients, top, radius, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `gaussian_smooth(coefficients, top, radius, sigma, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `wigner_3j(j1, j2, j3, m1, m2, m3)` | One symbol |
| `wigner_3j_range(j1, j2, m1, m2)` | `(j3_min, count)` |
| `wigner_3j_all(j1, j2, m1, m2)` | `(j3_min, symbols)` |
| `clebsch_gordan(j1, m1, j2, m2, j, m)` | One coefficient |
| `gaunt(l1, l2, l3, m1, m2, m3)` | One integral |
| `mask_coupling(w, top)` | Flat coupling matrix |
| `bin_matrix(m, top, edges)` | Flat binned matrix |
| `bin_spectrum(c, edges)` | Binned spectrum |
| `decouple(k, n, c, std_dev=None)` | Spectrum, or `[spectrum, standard deviations]` |
| `apodised_cap(theta, radius, width)` | Mask value, no unit |
| `apodised_cap_spectrum(radius, width, top)` | `W(l)` for degrees 0 through top |

`MAX_DEGREE` is 16384. It limits Legendre functions, scalar transforms,
scalar coefficient indices, grid work sizes and power spectra.
Spin functions have a degree limit of 4096. Rotation and Wigner degree limits
are 1024. These limits also apply to the uncertainty forms.
`spin_scratch_len` computes a work size without a degree limit.
Map and coefficient units agree. Power has squared coefficient units.
`power_spectrum` uncertainty and noise bias also have squared coefficient units.
The spin range is -2 through 2. `n_side` is from 1 through 4096.

## Vector, Wigner and mask functions

These functions have the same names as in Rust. Each section gives the call, the inputs, the result and the errors.
One example follows each group.

### vector_work_len

```python
vector_work_len(top: int, n_side: int) -> int
```

**In plain words:** It gives the size of the complex work buffer for the vector functions.

**Inputs:** `top`: top degree, at most 4096. `n_side`: grid size, 1 to 4096.

**Result:** The number of complex work slots, `2 * (12 n_side^2 + (top+1)^2)`. The package makes the buffer for you.

**It fails when:** `top` or `n_side` is outside its limit. The call raises `ShtError`.

### vector_synthesis

```python
vector_synthesis(gradient, curl, top, radius, n_side) -> list[list[float]]
```

**In plain words:** It builds the north and east maps of a tangent field from gradient and curl coefficients.

**Inputs:** `gradient` and `curl`: complex coefficients of the potentials `S` and `T`, `(top+1)(top+2)/2` items each. `top`: at most 4096. `radius`: the sphere radius, finite and above 0, in any length unit. `n_side`: grid size, 1 to 4096.

**Result:** A list `[north, east]` with the north and east maps of the tangent field, `12 n_side^2` pixels each, in the unit of the field. Degree 0 has no vector part.

**It fails when:** `top` or `n_side` is above 4096, `radius` is not finite or not above 0, or a list has the wrong length. The call raises `ShtError`.

### gradient_field

```python
gradient_field(coefficients, top, radius, n_side) -> list[list[float]]
```

**In plain words:** Same as `vector_synthesis` with no curl part: the gradient of a scalar field `S`, in units of `S` per length.

**Inputs:** `coefficients`: complex coefficients of a scalar field `S`, `(top+1)(top+2)/2` items. `top`, `radius` and `n_side` as in `vector_synthesis`.

**Result:** A list `[north, east]` with the north and east maps of the gradient, in units of `S` per length unit.

**It fails when:** as `vector_synthesis`. The call raises `ShtError`.

### vector_analysis

```python
vector_analysis(north, east, n_side, top, radius, iterations=0) -> list[list[complex]]
```

**In plain words:** It finds the gradient and curl coefficients of a wind field. It reverses `vector_synthesis` (tested to 1e-4 of the largest value after refinement).

**Inputs:** `north` and `east`: real maps of `12 n_side^2` pixels, in the unit of the field. `n_side`: 1 to 4096. `top`: at most 4096. `radius`: the sphere radius, finite and above 0. `iterations`: the number of refinement passes, 0 or more.

**Result:** A list `[gradient, curl]` with the gradient and curl coefficients, `(top+1)(top+2)/2` complex items each. It reverses `vector_synthesis`.

**It fails when:** `top` or `n_side` is above 4096, `radius` is not finite or not above 0, or a map has the wrong length. The call raises `ShtError`.

### divergence

```python
divergence(north, east, n_side, top, radius, iterations=0) -> list[complex]
```

**In plain words:** It gives the coefficients of the divergence of a wind field, in field unit per length. It is the Laplacian of the gradient part.

**Inputs:** The inputs of `vector_analysis`.

**Result:** The complex coefficients of the divergence, in field unit per length unit. It is the Laplacian of the gradient part.

**It fails when:** as `vector_analysis`. The call raises `ShtError`.

### vertical_curl

```python
vertical_curl(north, east, n_side, top, radius, iterations=0) -> list[complex]
```

**In plain words:** It gives the coefficients of the vertical curl of a wind field. Solid-body rotation `omega` has curl `2 omega cos(theta)`.

**Inputs:** The inputs of `vector_analysis`.

**Result:** The complex coefficients of the vertical curl, in field unit per length unit.

**It fails when:** as `vector_analysis`. The call raises `ShtError`.

```python
import pyrmathsht as sht

g = [0j, 1 + 0j, 0j]
north, east = sht.gradient_field(g, 1, 1.0, 1)
print(len(north), len(east))
grad, curl = sht.vector_analysis(north, east, 1, 1, 1.0, 3)
print([round(abs(c), 3) for c in grad])
print([round(abs(c), 3) for c in sht.divergence(north, east, 1, 1, 1.0, 3)])
n2, e2 = sht.vector_synthesis([0j] * 3, g, 1, 1.0, 1)
print([round(abs(c), 3) for c in sht.vertical_curl(n2, e2, 1, 1, 1.0, 3)])
print(sht.vector_work_len(1, 1))
```

Output:

```text
12 12
[0.0, 1.0, 0.0]
[0.0, 2.0, 0.0]
[0.0, 2.0, 0.0]
32
```

### laplacian

```python
laplacian(coefficients, top, radius, std_dev=None)
```

**In plain words:** It multiplies each coefficient of degree `l` by `-l(l+1)/R^2`, in place.

**Inputs:** `coefficients`: complex coefficients, `(top+1)(top+2)/2` items. `top`: at most 4096. `radius`: the sphere radius, finite and above 0, in any length unit. `std_dev`: optional, see `laplacian_u`.

**Result:** A list with the new coefficients, each one multiplied by `-l(l+1)/radius^2`. The input is not changed.

**It fails when:** `top` is above 4096, `radius` is not finite or not above 0, or the list has the wrong length. The call raises `ShtError`.

### inverse_laplacian

```python
inverse_laplacian(coefficients, top, radius, std_dev=None)
```

**In plain words:** It divides by `-l(l+1)/R^2`. Degree 0 has no inverse and is set to zero (the mean is lost).

**Inputs:** The inputs of `laplacian`.

**Result:** A list with the new coefficients, each one divided by `-l(l+1)/radius^2`. Degree 0 becomes zero, so the mean is lost.

**It fails when:** as `laplacian`. The call raises `ShtError`.

### gaussian_smooth

```python
gaussian_smooth(coefficients, top, radius, sigma, std_dev=None)
```

**In plain words:** It multiplies degree `l` by `exp(-l(l+1) sigma^2 / (2 R^2))`, a Gaussian of width `sigma` (a length) on the sphere.

**Inputs:** The inputs of `laplacian`, and `sigma`: the width of the Gaussian, finite, 0 or more, in the length unit of `radius`.

**Result:** A list with the new coefficients, each one multiplied by `exp(-l(l+1) sigma^2 / (2 radius^2))`.

**It fails when:** as `laplacian`, or `sigma` is negative or not finite. The call raises `ShtError`.

### laplacian_u, inverse_laplacian_u, gaussian_smooth_u

```python
laplacian(coefficients, top, radius, std_dev)
```

**In plain words:** The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`.

**Inputs:** The inputs of `laplacian`, and `std_dev`: one non-negative standard uncertainty for all, or one for each real and imaginary part.

**Result:** A list `[values, variance]`, the new coefficients and one variance triple for each: variance of the real part, of the imaginary part, and their covariance. The variance is exact for a diagonal linear operator. `inverse_laplacian_u` and `gaussian_smooth_u` work the same way through the `std_dev` argument of `inverse_laplacian` and `gaussian_smooth`.

**It fails when:** as `laplacian`, or `std_dev` is negative, not finite or of a wrong length. The call raises `ShtError`.

```python
import pyrmathsht as sht

print([abs(c) for c in sht.laplacian([0j, 1 + 0j, 0j], 1, 2.0)])
print([abs(c) for c in sht.inverse_laplacian([1 + 0j, 2 + 0j, 0j], 1, 1.0)])
print([abs(c) for c in sht.gaussian_smooth([1 + 0j, 0j, 0j], 1, 1.0, 0.1)])
```

Output:

```text
[0.0, 0.5, 0.0]
[0.0, 1.0, 0.0]
[1.0, 0.0, 0.0]
```

### wigner_3j

```python
wigner_3j(j1: int, j2: int, j3: int, m1: int, m2: int, m3: int) -> float
```

**In plain words:** It gives the Wigner 3j symbol `(j1 j2 j3; m1 m2 m3)`. This number says how three angular momenta couple to zero total.

**Inputs:** Integer degrees `j1`, `j2` (at most 1023) and `j3` (at most 2046), and orders `m1`, `m2`, `m3` with `|m| <= j` for each column. No unit.

**Result:** One number, the symbol `(j1 j2 j3; m1 m2 m3)`. It is 0 when `m1 + m2 + m3` is not 0 or `j3` is outside `|j1 - j2| .. j1 + j2`.

**It fails when:** a degree is above its limit or an order is larger than its degree. The error names the argument. The call raises `ShtError`.

### wigner_3j_range

```python
wigner_3j_range(j1: int, j2: int, m1: int, m2: int) -> tuple[int, int]
```

**In plain words:** It gives the smallest third degree and the number of third degrees of one family. Use the count as the length of `out` for `wigner_3j_all`.

**Inputs:** Integer `j1`, `j2` (at most 1023) and `m1`, `m2` with `|m| <= j`.

**Result:** A tuple `(j3_min, count)` with the smallest third degree and the number of third degrees of the family.

**It fails when:** a degree is above 1023 or an order is larger than its degree. The call raises `ShtError`.

### wigner_3j_all

```python
wigner_3j_all(j1: int, j2: int, m1: int, m2: int) -> tuple[int, list[float]]
```

**In plain words:** It fills the symbols of all allowed third degrees in one call. It is the fast way to get many values.

**Inputs:** As `wigner_3j_range`. The package makes the output buffer from the count.

**Result:** A tuple `(j3_min, symbols)` with the smallest third degree `j3_min` and the symbols `(j1 j2 j3; m1 m2 -m1-m2)` for `j3 = j3_min`, `j3_min + 1`, and so on.

**It fails when:** an argument is invalid, as `wigner_3j_range`. The call raises `ShtError`.

### clebsch_gordan

```python
clebsch_gordan(j1: int, m1: int, j2: int, m2: int, j: int, m: int) -> float
```

**In plain words:** It gives the Clebsch-Gordan coefficient `<j1 m1 j2 m2 | j m>`: the share of the coupled state `|j m>` in the product state `|j1 m1>|j2 m2>`.

**Inputs:** Integer degrees `j1`, `j2` (at most 1023) and `j` (at most 2046), and orders with `|m| <= j` for each state. Note the order of the arguments: degree, order, degree, order, degree, order.

**Result:** One number, the coefficient `<j1 m1 j2 m2 | j m>` with the Condon and Shortley sign rule. It is 0 when `m1 + m2 != m` or the triangle rule fails.

**It fails when:** a degree is above its limit or an order is larger than its degree. The call raises `ShtError`.

### gaunt

```python
gaunt(l1: int, l2: int, l3: int, m1: int, m2: int, m3: int) -> float
```

**In plain words:** It gives the integral over the sphere of three spherical harmonics. You need it for the product of two patterns.

**Inputs:** Integer degrees `l1`, `l2` (at most 1023) and `l3` (at most 2046), and orders with `|m| <= l`.

**Result:** One number, the integral over the sphere of `Y(l1,m1) Y(l2,m2) Y(l3,m3)`, with no conjugate. It is 0 when the orders do not sum to 0, the triangle rule fails or `l1 + l2 + l3` is odd.

**It fails when:** a degree is above its limit or an order is larger than its degree. The call raises `ShtError`.

```python
import pyrmathsht as sht

print(sht.wigner_3j_range(2, 3, 1, -1))
low, symbols = sht.wigner_3j_all(1, 1, 0, 0)
print(low, [round(s, 6) for s in symbols])
print(round(sht.wigner_3j(1, 1, 0, 0, 0, 0), 6))
print(round(sht.clebsch_gordan(1, 0, 1, 0, 0, 0), 6))
print(round(sht.gaunt(0, 0, 0, 0, 0, 0), 6))
```

Output:

```text
(1, 5)
0 [-0.57735, 0.0, 0.365148]
-0.57735
-0.57735
0.282095
```

### mask_coupling

```python
mask_coupling(w: Sequence[float], top: int) -> list[float]
```

**In plain words:** It builds the matrix that tells how much power of degree `l2` leaks into degree `l1` because of the mask.

**Inputs:** `w`: the mask spectrum `W(l)`, finite and not negative, at least one value; give it up to degree `2 * top`. `top`: at most 1023.

**Result:** A list with the flat matrix of `(top+1)^2` values, row `l1` first. Item `l1 * (top+1) + l2` is `M(l1, l2)`, with no unit. A mask equal to 1 gives the unit matrix.

**It fails when:** `top` is above 1023, or `w` is empty, has a value that is not finite, or is negative. The call raises `ShtError`.

### bin_matrix

```python
bin_matrix(m: Sequence[float], top: int, edges: Sequence[int]) -> list[float]
```

**In plain words:** It merges the matrix into bands of degrees, so the problem is small and can be solved.

**Inputs:** `m`: the matrix of `mask_coupling`. `top`: at most 1023. `edges`: rising integer bin edges; bin `b` holds the degrees `edges[b]` up to but not including `edges[b+1]`. The last edge is at most `top + 1`.

**Result:** The flat binned matrix of `(len(edges)-1)^2` values. The true spectrum is taken as constant inside a bin.

**It fails when:** `top` is above 1023, `edges` has fewer than 2 items, does not rise strictly or ends above `top + 1`, or `m` has the wrong length. The call raises `ShtError`.

### bin_spectrum

```python
bin_spectrum(c: Sequence[float], edges: Sequence[int]) -> list[float]
```

**In plain words:** It averages a spectrum over the same bands.

**Inputs:** `c`: a spectrum. `edges`: rising integer bin edges; the last edge is at most the length of `c`.

**Result:** One value for each bin: the mean of `c` over the degrees of the bin, in the unit of `c`.

**It fails when:** `edges` is invalid. The call raises `ShtError`.

### decouple

```python
decouple(k: Sequence[float], n: int, c: Sequence[float], std_dev=None)
```

**In plain words:** It solves for the binned spectrum of the sky from the binned spectrum of the masked field.

**Inputs:** `k`: the binned matrix, `n` by `n`, flat, finite. `n`: 1 to 1023. `c`: the binned spectrum of the masked field, `n` values. `std_dev`: optional, one non-negative standard uncertainty for each `c` value.

**Result:** A list of `n` values, or `[values, standard deviations]` with `std_dev` with `x` such that `K x = c`, in the unit of `c`. With `std_dev` the result also has the standard deviation of each value: `u(x_i)^2 = sum over j of (K^-1)_ij^2 u(c_j)^2`. `K` is taken as exact.

**It fails when:** `n` is 0 or above 1023, `k` is not finite, a list has the wrong length, or the matrix cannot be solved (condition number above about 6.7e7). In the last case the error names `k`: use wider bins. The call raises `ShtError`.

### decouple_u

```python
decouple(k, n, c, std_dev)
```

**In plain words:** It does the same as `decouple` and also gives the uncertainty of each result.

**Inputs:** As `decouple`, with `std_dev`.

**Result:** A list `[values, standard deviations]`, the same values as `decouple` and their standard deviations.

**It fails when:** as `decouple`, or `std_dev` is negative or not finite. The call raises `ShtError`.

### apodised_cap

```python
apodised_cap(theta: float, radius: float, width: float) -> float
```

**In plain words:** It gives the value of a smooth round mask at one colatitude.

**Inputs:** `theta` in `[0, pi]`, `radius` in `(0, pi]` and `width` in `[0, radius]`, all in radians. The cap is centred on the pole.

**Result:** One number with no unit: 1 for `theta <= radius - width`, 0 for `theta >= radius`, and a smooth cosine step between.

**It fails when:** an argument is out of range. The error names it. The call raises `ShtError`.

### apodised_cap_spectrum

```python
apodised_cap_spectrum(radius: float, width: float, top: int) -> list[float]
```

**In plain words:** It gives `W(l)` of that cap, ready for `mask_coupling`.

**Inputs:** `radius` and `width` as in `apodised_cap`. `top`: at most 2046.

**Result:** A list with `W(l)` for `l = 0` to `top`, ready for `mask_coupling`. The package makes the work buffer.

**It fails when:** `top`, `radius` or `width` is out of range. The call raises `ShtError`.

```python
import math

import pyrmathsht as sht

print([round(x, 9) for x in sht.mask_coupling([4 * math.pi, 0.0, 0.0], 1)])
print(sht.bin_matrix([1.0, 0.0, 0.0, 1.0], 1, [0, 2]))
print(sht.bin_spectrum([1.0, 3.0, 5.0, 7.0], [0, 2, 4]))
print(sht.decouple([2.0, 0.0, 0.0, 4.0], 2, [2.0, 2.0]))
print(sht.apodised_cap(0.75, 1.0, 0.5))
print([round(x, 9) for x in sht.apodised_cap_spectrum(math.pi, 0.0, 2)])
```

Output:

```text
[1.0, 0.0, 0.0, 1.0]
[1.0]
[2.0, 6.0]
[1.0, 0.5]
0.5
[12.566370614, 0.0, 0.0]
```


Every function of the Rust crate is in this package. The `_u` forms of the Laplacian, smoothing and `decouple` are the `std_dev` form of the plain function.

## Release notes

The list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sht/blob/main/CHANGELOG.md).

## Technical notes

### Check

Run `tools/gate.sh` from the repository. It builds the wheel offline and tests
its contents in an isolated directory. Tests replay the generated fixtures on
four threads, check all public functions, and compare uncertainty bits with
the C exports. They also compare exact variance with a direct kernel sum.
No fixture is edited by these checks.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

`bin_spectrum_u`: Not exported. The Python form comes with its own task.

Not in this language: `bin_spectrum_u`. The measured Rust form has its own binding task.
