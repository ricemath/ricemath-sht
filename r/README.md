# ricemathsht for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

This library turns a map on a sphere into smooth wave patterns.
It turns the patterns back into a map.
It also rotates patterns and carries measurement errors through the calculation.
It calls the ricemath-sht C library.

## Install

Use R and a C compiler. Build the C library with Rust and Cargo first.
Run these commands from the source folder:

```sh
cargo build --offline --locked --release -p ricemath-sht-capi
R CMD INSTALL r
```

The locked Rust dependency must be in the local Cargo cache.
For an R source archive, set `RICEMATH_SHT_ROOT` to the full path of the
ricemath-sht source folder before you install. This folder must contain the
built C static library and its header. The installed R package includes the
C library. It needs no Rust compiler at run time.
The licence is MIT. The C library is MIT OR Apache-2.0.

## Example

```r
library(ricemathsht)
grid <- Grid("gauss_legendre", 1, 1)
map <- synthesis(c(0+0i), 0, grid)
print(map)
# [1] 0
print(analysis(map, grid, 0))
# [1] 0+0i
print(coefficient_index(2, 2, 1))
# [1] 4
```

## Inputs, units and errors

Use numeric vectors for real arrays and complex vectors for complex arrays.
All functions accept `precision = "f64"` or `precision = "f32"`.
R stores both results as double values; `f32` calls the C float functions.
Angles are in radians. Cosines and weights have no unit.
Map and coefficient units agree. Power has squared coefficient units.

The scalar coefficient array holds `(top+1)*(top+2)/2` items.
Orders run from zero to `top`; degrees rise inside each order.
Order-zero coefficients must be real.
Spin arrays hold `(top+1)^2` items, with orders from `-top` to `top`.
**The index helpers return C indices that start at zero. Add 1 for R indexing.**
Maps run ring by ring from north to south, then eastward within each ring.

Scalar degrees are at most 16384. Spin degrees are at most 4096.
Wigner matrices and rotations have degrees at most 1024.
Spin is from -2 to 2. `n_side` is from 1 to 4096.

A rejected input raises an R error. Use `tryCatch` to handle it.
For example, `tryCatch(legendre_value(0, 0, 2), error = conditionMessage)`
returns a message with status 1 and the name `x`.
The status is 1 for invalid input, 2 for length, 3 for overflow,
4 for a null pointer and 5 for an internal error.
R checks type and integer range before the C call.

## Uncertainties

The functions `synthesis`, `analysis`, `rotate`, `power_spectrum`,
`spin_synthesis` and `spin_analysis` accept `std_dev = NULL`.
Give one finite nonnegative standard deviation for all input parts,
or a vector with one value for each real input part.
For complex input, put real and imaginary deviations in turn.
These optional arguments call the header functions with `_u` endings.

Without `std_dev`, the result is a vector.
With `std_dev`, the result is a named list:

- `synthesis`: `map`, `uncertainty` (standard deviations).
- `analysis`: `coefficients`, `variance`.
- `rotate`: `coefficients`, `uncertainty` (variance triples).
- `power_spectrum`: `out` (power), `uncertainty`, `noise_bias`.
- `spin_synthesis`: `map`, `variance`.
- `spin_analysis`: `coefficients`, `variance`.

Variance arrays are flat triples: variance of the real part,
variance of the imaginary part, then covariance.
Variance units are the square of the output unit.
Linear transform variances are exact for independent input errors.
Power and polar uncertainties use first derivatives.

## Functions

`Grid(rings, count, longitudes = 0)` makes a grid.
The ring name is `gauss_legendre`, `clenshaw_curtis`, `fejer` or `driscoll_healy`.
Counts are integers. Supply a positive longitude count for transforms.
Gauss-Legendre needs at least `top+1` rings; other grids need `2*(top+1)`.
Each grid needs at least `2*top+1` longitudes.
Clenshaw-Curtis needs at least two rings.
Transforms allocate their work arrays for you.

### gauss_legendre_rings

```r
gauss_legendre_rings(count, precision = "f64")
```

It gives the rings of a grid that is best for adding up a function on a sphere. For each ring it gives the cosine of the colatitude and a weight. You need it when you want the grid of a Gauss–Legendre transform.

`count` is the number of rings. Returns a list with `cosines` and `weights`.

### legendre_column

```r
legendre_column(m, cosine, count, precision = "f64")
```

It gives the latitude part of the wave patterns of one order, for many degrees at once. You need it to build your own transform or to check a pattern.

`m` is the order; `cosine` is the colatitude cosine. `count` is the number of degrees. Returns a numeric vector.

### legendre_value

```r
legendre_value(m, degree, x, precision = "f64")
```

It gives one value of the latitude part of one wave pattern. You need it when you want one degree, not a whole column.

`m` is the order; `degree` is the degree; `x` is the colatitude cosine. Returns one number.

### ring_weights

```r
ring_weights(rings, precision = "f64")
```

It gives the rings and the weights for any of the four grid families. You need it when you want to see or reuse the rings that a transform uses.

`rings` is a Grid. Returns a list with `cosines` and `weights`.

### coefficient_index

```r
coefficient_index(top, l, m, precision = "f64")
```

It tells where the coefficient of one degree and one order sits in the coefficient array. You need it to read or write a single coefficient.

`top` is the top degree; `l` is the degree; `m` is the order. Returns one zero-based index.

### grid_scratch_len

```r
grid_scratch_len(grid, top, precision = "f64")
```

It tells how many work slots a transform needs for a given grid and top degree. Call it before you make the scratch buffer. It is a method of `Grid`.

`grid` is a Grid; `top` is the top degree. Returns the number of real work slots.

### synthesis_at

```r
synthesis_at(coefficients, top, longitude, cosine, precision = "f64")
```

It gives the value of the map at one point on the sphere, from the coefficients. You need it for a single location. For a whole grid use `synthesis`.

`coefficients` is a complex vector; `top` is the top degree. `longitude` is radians; `cosine` is the colatitude cosine. Returns one real sample.

### synthesis

```r
synthesis(coefficients, top, grid, std_dev = NULL, precision = "f64")
```

It builds a map from coefficients on a ring grid. You need it to see the sky or the field that your coefficients describe.

`coefficients` is a complex vector; `top` is the top degree; `grid` is a Grid. Returns a real map, with optional uncertainties as above.

### analysis

```r
analysis(map, grid, top, std_dev = NULL, precision = "f64")
```

It finds the coefficients of a map that you measured on a ring grid. You need it to learn which wave patterns the map holds.

`map` is a real vector; `grid` is a Grid; `top` is the top degree. Returns complex coefficients, with optional variances as above.

### wigner_d

```r
wigner_d(l, beta, precision = "f64")
```

It gives the table of numbers that says how the patterns of one degree mix when you tilt the sphere. You need it to build a rotation of your own.

`l` is the degree; `beta` is radians. Returns a flat row-major matrix with `(2*l+1)^2` values.

### rotate

```r
rotate(coefficients, top, alpha, beta, gamma, std_dev = NULL, precision = "f64")
```

It turns a whole sky to a new orientation. You need it when you move from one coordinate frame to another, for example from the frame of the Earth to the frame of the sky.

`coefficients` is a complex vector; `top` is the top degree. `alpha`, `beta` and `gamma` are Euler angles in radians. Returns a new complex vector, with optional variances as above.

### power_spectrum

```r
power_spectrum(coefficients, top, std_dev = NULL, precision = "f64")
```

It finds how strong the map is at each size of pattern. You need it to summarize a map in one curve, as is common for the sky.

`coefficients` is a complex vector; `top` is the top degree. Returns power for each degree, with optional standard uncertainties and noise bias as above.

### spin_column

```r
spin_column(spin, m, theta, count, precision = "f64")
```

It gives the spin-weighted patterns of one order for many degrees at once. You need it to build a transform of your own for fields with spin.

`spin` is the spin; `m` is a signed order; `theta` is colatitude in radians. `count` is the number of values, starting at degree `max(abs(spin), abs(m))`. Returns a numeric vector.

### spin_value

```r
spin_value(spin, m, degree, theta, precision = "f64")
```

It gives one value of the spin-weighted pattern of one degree and order. You need it to check one pattern of a field with spin.

`spin` is the spin; `m` is a signed order; `degree` is the degree; `theta` is colatitude in radians. Returns one number.

### equal_area_rings

```r
equal_area_rings(n_side, precision = "f64")
```

It lists the rings of the equal-area pixel grid. For each ring it gives the cosine of the colatitude, the number of pixels and the first longitude. You need it to place the pixels.

`n_side` sets the grid size. Returns flat triples: colatitude cosine, pixel count, first longitude in radians.

### equal_area_pixels

```r
equal_area_pixels(n_side, precision = "f64")
```

It gives the number of pixels of the equal-area grid. You need it to make a map buffer of the right size.

`n_side` sets the grid size. Returns the integer count `12*n_side^2`.

### spin_scratch_len

```r
spin_scratch_len(top, precision = "f64")
```

It tells how many work slots the spin transforms need. Call it before you make the scratch buffer.

`top` is the top degree. Returns the integer number of real work slots. Overflow raises an error.

### spin_coefficient_index

```r
spin_coefficient_index(top, l, m, precision = "f64")
```

It tells where the coefficient of one degree and order sits in the coefficient array of a spin field. You need it to read or write one coefficient.

`top` is the top degree; `l` is the degree; `m` is a signed order. Returns one zero-based index.

### spin_synthesis

```r
spin_synthesis(spin, coefficients, top, n_side, std_dev = NULL, precision = "f64")
```

It builds a map of a field with spin on the equal-area grid from its coefficients. You need it to see the field that your coefficients describe.

`spin` is the spin; `coefficients` is a complex vector; `top` is the top degree; `n_side` sets the grid size. Returns a complex pixel vector, with optional variances as above.

### spin_analysis

```r
spin_analysis(spin, map, n_side, top, std_dev = NULL, precision = "f64")
```

It finds the coefficients of a field with spin that you measured on the equal-area grid. You need it to see which patterns the field holds.

`spin` is the spin; `map` is a complex pixel vector; `n_side` sets the grid size; `top` is the top degree. Returns complex coefficients, with optional variances as above.

### spin_analysis_refined

```r
spin_analysis_refined(spin, map, n_side, top, iterations, precision = "f64")
```

It finds the coefficients like `spin_analysis` and then repeats the analysis on the part that is left over, to make the error smaller. You need it when the plain analysis is not accurate enough.

The inputs are those of `spin_analysis`, plus the integer repeat count `iterations`. Returns complex coefficients after residual correction. There is no uncertainty argument.

### polar

```r
polar(value, variance, precision = "f64")
```

It turns a complex number and its uncertainty into a size and an angle, each with its own uncertainty. You need it when you want the amplitude and the phase of one coefficient.

`value` is one complex number; `variance` is a numeric triple. Returns amplitude, its standard deviation, phase in radians, and its standard deviation in radians.

### synthesis_u

```r
synthesis(coefficients, top, grid, std_dev = sd)
```

**In plain words:** It builds the map like `synthesis` and also gives the uncertainty of each map value. You need it when your coefficients have known errors.

**Inputs:** The inputs of `synthesis`, and `std_dev`: one non-negative standard uncertainty for all inputs, or one for each real input part.

**Result:** The result of `synthesis` with its variances, as the section of `synthesis` says. R has no function with the name `synthesis_u`: give `std_dev` to `synthesis`.

**It fails when:** `synthesis` fails, or `std_dev` is negative, not finite or of a wrong length. The call gives an R error.

### analysis_u

```r
analysis(map, grid, top, std_dev = sd)
```

**In plain words:** It finds the coefficients like `analysis` and also gives the uncertainty of each one. You need it when your map values have known errors.

**Inputs:** The inputs of `analysis`, and `std_dev`: one non-negative standard uncertainty for all inputs, or one for each real input part.

**Result:** The result of `analysis` with its variances, as the section of `analysis` says. R has no function with the name `analysis_u`: give `std_dev` to `analysis`.

**It fails when:** `analysis` fails, or `std_dev` is negative, not finite or of a wrong length. The call gives an R error.

### rotate_u

```r
rotate(coefficients, top, alpha, beta, gamma, std_dev = sd)
```

**In plain words:** It rotates like `rotate` and also gives the uncertainty of each rotated coefficient. You need it when your coefficients have errors.

**Inputs:** The inputs of `rotate`, and `std_dev`: one non-negative standard uncertainty for all inputs, or one for each real input part.

**Result:** The result of `rotate` with its variances, as the section of `rotate` says. R has no function with the name `rotate_u`: give `std_dev` to `rotate`.

**It fails when:** `rotate` fails, or `std_dev` is negative, not finite or of a wrong length. The call gives an R error.

### power_spectrum_u

```r
power_spectrum(coefficients, top, std_dev = sd)
```

**In plain words:** It finds the power spectrum like `power_spectrum`, and also gives its uncertainty and the bias that noise adds. You need it when you measure a sky with noise.

**Inputs:** The inputs of `power_spectrum`, and `std_dev`: one non-negative standard uncertainty for all inputs, or one for each real input part.

**Result:** The result of `power_spectrum` with its variances, as the section of `power_spectrum` says. R has no function with the name `power_spectrum_u`: give `std_dev` to `power_spectrum`.

**It fails when:** `power_spectrum` fails, or `std_dev` is negative, not finite or of a wrong length. The call gives an R error.

### spin_synthesis_u

```r
spin_synthesis(spin, coefficients, top, n_side, std_dev = sd)
```

**In plain words:** It builds the spin map like `spin_synthesis` and also gives the variance of each pixel. You need it when your coefficients have errors.

**Inputs:** The inputs of `spin_synthesis`, and `std_dev`: one non-negative standard uncertainty for all inputs, or one for each real input part.

**Result:** The result of `spin_synthesis` with its variances, as the section of `spin_synthesis` says. R has no function with the name `spin_synthesis_u`: give `std_dev` to `spin_synthesis`.

**It fails when:** `spin_synthesis` fails, or `std_dev` is negative, not finite or of a wrong length. The call gives an R error.

### spin_analysis_u

```r
spin_analysis(spin, map, n_side, top, std_dev = sd)
```

**In plain words:** It finds the spin coefficients like `spin_analysis` and also gives the variance of each one. You need it when the pixels of your map have errors.

**Inputs:** The inputs of `spin_analysis`, and `std_dev`: one non-negative standard uncertainty for all inputs, or one for each real input part.

**Result:** The result of `spin_analysis` with its variances, as the section of `spin_analysis` says. R has no function with the name `spin_analysis_u`: give `std_dev` to `spin_analysis`.

**It fails when:** `spin_analysis` fails, or `std_dev` is negative, not finite or of a wrong length. The call gives an R error.

## Vector, Wigner and mask functions

These functions have the same names as in Rust. Each section gives the call, the inputs, the result and the errors.
One example follows each group.

### vector_work_len

```r
vector_work_len(top, n_side, precision = "f64")
```

**In plain words:** It gives the size of the complex work buffer for the vector functions.

**Inputs:** `top`: top degree, at most 4096. `n_side`: grid size, 1 to 4096.

**Result:** The number of complex work slots, `2 * (12 n_side^2 + (top+1)^2)`. The package makes the buffer for you.

**It fails when:** `top` or `n_side` is outside its limit. The call gives an R error.

### vector_synthesis

```r
vector_synthesis(gradient, curl, top, radius, n_side, precision = "f64")
```

**In plain words:** It builds the north and east maps of a tangent field from gradient and curl coefficients.

**Inputs:** `gradient` and `curl`: complex coefficients of the potentials `S` and `T`, `(top+1)(top+2)/2` items each. `top`: at most 4096. `radius`: the sphere radius, finite and above 0, in any length unit. `n_side`: grid size, 1 to 4096.

**Result:** A list with `north` and `east` with the north and east maps of the tangent field, `12 n_side^2` pixels each, in the unit of the field. Degree 0 has no vector part.

**It fails when:** `top` or `n_side` is above 4096, `radius` is not finite or not above 0, or a list has the wrong length. The call gives an R error.

### gradient_field

```r
gradient_field(coefficients, top, radius, n_side, precision = "f64")
```

**In plain words:** Same as `vector_synthesis` with no curl part: the gradient of a scalar field `S`, in units of `S` per length.

**Inputs:** `coefficients`: complex coefficients of a scalar field `S`, `(top+1)(top+2)/2` items. `top`, `radius` and `n_side` as in `vector_synthesis`.

**Result:** A list with `north` and `east` with the north and east maps of the gradient, in units of `S` per length unit.

**It fails when:** as `vector_synthesis`. The call gives an R error.

### vector_analysis

```r
vector_analysis(north, east, n_side, top, radius, iterations = 0, precision = "f64")
```

**In plain words:** It finds the gradient and curl coefficients of a wind field. It reverses `vector_synthesis` (tested to 1e-4 of the largest value after refinement).

**Inputs:** `north` and `east`: real maps of `12 n_side^2` pixels, in the unit of the field. `n_side`: 1 to 4096. `top`: at most 4096. `radius`: the sphere radius, finite and above 0. `iterations`: the number of refinement passes, 0 or more.

**Result:** A list with `gradient` and `curl` with the gradient and curl coefficients, `(top+1)(top+2)/2` complex items each. It reverses `vector_synthesis`.

**It fails when:** `top` or `n_side` is above 4096, `radius` is not finite or not above 0, or a map has the wrong length. The call gives an R error.

### divergence

```r
divergence(north, east, n_side, top, radius, iterations = 0, precision = "f64")
```

**In plain words:** It gives the coefficients of the divergence of a wind field, in field unit per length. It is the Laplacian of the gradient part.

**Inputs:** The inputs of `vector_analysis`.

**Result:** The complex coefficients of the divergence, in field unit per length unit. It is the Laplacian of the gradient part.

**It fails when:** as `vector_analysis`. The call gives an R error.

### vertical_curl

```r
vertical_curl(north, east, n_side, top, radius, iterations = 0, precision = "f64")
```

**In plain words:** It gives the coefficients of the vertical curl of a wind field. Solid-body rotation `omega` has curl `2 omega cos(theta)`.

**Inputs:** The inputs of `vector_analysis`.

**Result:** The complex coefficients of the vertical curl, in field unit per length unit.

**It fails when:** as `vector_analysis`. The call gives an R error.

```r
library(ricemathsht)
g <- c(0+0i, 1+0i, 0+0i)
v <- gradient_field(g, 1, 1, 1)
print(c(length(v$north), length(v$east)))
a <- vector_analysis(v$north, v$east, 1, 1, 1, 3)
print(round(Mod(a$gradient), 3))
print(round(Mod(divergence(v$north, v$east, 1, 1, 1, 3)), 3))
w <- vector_synthesis(c(0+0i, 0+0i, 0+0i), g, 1, 1, 1)
print(round(Mod(vertical_curl(w$north, w$east, 1, 1, 1, 3)), 3))
print(vector_work_len(1, 1))
```

Output:

```text
[1] 12 12
[1] 0 1 0
[1] 0 2 0
[1] 0 2 0
[1] 32
```

### laplacian

```r
laplacian(coefficients, top, radius, std_dev = NULL, precision = "f64")
```

**In plain words:** It multiplies each coefficient of degree `l` by `-l(l+1)/R^2`, in place.

**Inputs:** `coefficients`: complex coefficients, `(top+1)(top+2)/2` items. `top`: at most 4096. `radius`: the sphere radius, finite and above 0, in any length unit. `std_dev`: optional, see `laplacian_u`.

**Result:** A vector, or a list of named parts with the new coefficients, each one multiplied by `-l(l+1)/radius^2`. The input is not changed.

**It fails when:** `top` is above 4096, `radius` is not finite or not above 0, or the list has the wrong length. The call gives an R error.

### inverse_laplacian

```r
inverse_laplacian(coefficients, top, radius, std_dev = NULL, precision = "f64")
```

**In plain words:** It divides by `-l(l+1)/R^2`. Degree 0 has no inverse and is set to zero (the mean is lost).

**Inputs:** The inputs of `laplacian`.

**Result:** A vector, or a list of named parts with the new coefficients, each one divided by `-l(l+1)/radius^2`. Degree 0 becomes zero, so the mean is lost.

**It fails when:** as `laplacian`. The call gives an R error.

### gaussian_smooth

```r
gaussian_smooth(coefficients, top, radius, sigma, std_dev = NULL, precision = "f64")
```

**In plain words:** It multiplies degree `l` by `exp(-l(l+1) sigma^2 / (2 R^2))`, a Gaussian of width `sigma` (a length) on the sphere.

**Inputs:** The inputs of `laplacian`, and `sigma`: the width of the Gaussian, finite, 0 or more, in the length unit of `radius`.

**Result:** A vector, or a list of named parts with the new coefficients, each one multiplied by `exp(-l(l+1) sigma^2 / (2 radius^2))`.

**It fails when:** as `laplacian`, or `sigma` is negative or not finite. The call gives an R error.

### laplacian_u, inverse_laplacian_u, gaussian_smooth_u

```r
laplacian(coefficients, top, radius, std_dev = sd)
```

**In plain words:** The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`.

**Inputs:** The inputs of `laplacian`, and `std_dev`: one non-negative standard uncertainty for all, or one for each real and imaginary part.

**Result:** A list with named parts `coefficients` and `uncertainty`, the new coefficients and one variance triple for each: variance of the real part, of the imaginary part, and their covariance. The variance is exact for a diagonal linear operator. `inverse_laplacian_u` and `gaussian_smooth_u` work the same way through the `std_dev` argument of `inverse_laplacian` and `gaussian_smooth`.

**It fails when:** as `laplacian`, or `std_dev` is negative, not finite or of a wrong length. The call gives an R error.

```r
library(ricemathsht)
print(Mod(laplacian(c(0+0i, 1+0i, 0+0i), 1, 2)))
print(Mod(inverse_laplacian(c(1+0i, 2+0i, 0+0i), 1, 1)))
print(Mod(gaussian_smooth(c(1+0i, 0+0i, 0+0i), 1, 1, 0.1)))
```

Output:

```text
[1] 0.0 0.5 0.0
[1] 0 1 0
[1] 1 0 0
```

### wigner_3j

```r
wigner_3j(j1, j2, j3, m1, m2, m3, precision = "f64")
```

**In plain words:** It gives the Wigner 3j symbol `(j1 j2 j3; m1 m2 m3)`. This number says how three angular momenta couple to zero total.

**Inputs:** Integer degrees `j1`, `j2` (at most 1023) and `j3` (at most 2046), and orders `m1`, `m2`, `m3` with `|m| <= j` for each column. No unit.

**Result:** One number, the symbol `(j1 j2 j3; m1 m2 m3)`. It is 0 when `m1 + m2 + m3` is not 0 or `j3` is outside `|j1 - j2| .. j1 + j2`.

**It fails when:** a degree is above its limit or an order is larger than its degree. The error names the argument. The call gives an R error.

### wigner_3j_range

```r
wigner_3j_range(j1, j2, m1, m2, precision = "f64")
```

**In plain words:** It gives the smallest third degree and the number of third degrees of one family. Use the count as the length of `out` for `wigner_3j_all`.

**Inputs:** Integer `j1`, `j2` (at most 1023) and `m1`, `m2` with `|m| <= j`.

**Result:** A numeric vector `c(j3_min, count)` with the smallest third degree and the number of third degrees of the family.

**It fails when:** a degree is above 1023 or an order is larger than its degree. The call gives an R error.

### wigner_3j_all

```r
wigner_3j_all(j1, j2, m1, m2, precision = "f64")
```

**In plain words:** It fills the symbols of all allowed third degrees in one call. It is the fast way to get many values.

**Inputs:** As `wigner_3j_range`. The package makes the output buffer from the count.

**Result:** A list with `first` (the smallest j3) and `out` with the smallest third degree `j3_min` and the symbols `(j1 j2 j3; m1 m2 -m1-m2)` for `j3 = j3_min`, `j3_min + 1`, and so on.

**It fails when:** an argument is invalid, as `wigner_3j_range`. The call gives an R error.

### clebsch_gordan

```r
clebsch_gordan(j1, m1, j2, m2, j, m, precision = "f64")
```

**In plain words:** It gives the Clebsch-Gordan coefficient `<j1 m1 j2 m2 | j m>`: the share of the coupled state `|j m>` in the product state `|j1 m1>|j2 m2>`.

**Inputs:** Integer degrees `j1`, `j2` (at most 1023) and `j` (at most 2046), and orders with `|m| <= j` for each state. Note the order of the arguments: degree, order, degree, order, degree, order.

**Result:** One number, the coefficient `<j1 m1 j2 m2 | j m>` with the Condon and Shortley sign rule. It is 0 when `m1 + m2 != m` or the triangle rule fails.

**It fails when:** a degree is above its limit or an order is larger than its degree. The call gives an R error.

### gaunt

```r
gaunt(l1, l2, l3, m1, m2, m3, precision = "f64")
```

**In plain words:** It gives the integral over the sphere of three spherical harmonics. You need it for the product of two patterns.

**Inputs:** Integer degrees `l1`, `l2` (at most 1023) and `l3` (at most 2046), and orders with `|m| <= l`.

**Result:** One number, the integral over the sphere of `Y(l1,m1) Y(l2,m2) Y(l3,m3)`, with no conjugate. It is 0 when the orders do not sum to 0, the triangle rule fails or `l1 + l2 + l3` is odd.

**It fails when:** a degree is above its limit or an order is larger than its degree. The call gives an R error.

```r
library(ricemathsht)
print(wigner_3j_range(2, 3, 1, -1))
s <- wigner_3j_all(1, 1, 0, 0)
print(s$first)
print(round(s$out, 6))
print(round(wigner_3j(1, 1, 0, 0, 0, 0), 6))
print(round(clebsch_gordan(1, 0, 1, 0, 0, 0), 6))
print(round(gaunt(0, 0, 0, 0, 0, 0), 6))
```

Output:

```text
[1] 1 5
[1] 0
[1] -0.577350  0.000000  0.365148
[1] -0.57735
[1] -0.57735
[1] 0.282095
```

### mask_coupling

```r
mask_coupling(w, top, precision = "f64")
```

**In plain words:** It builds the matrix that tells how much power of degree `l2` leaks into degree `l1` because of the mask.

**Inputs:** `w`: the mask spectrum `W(l)`, finite and not negative, at least one value; give it up to degree `2 * top`. `top`: at most 1023.

**Result:** A vector, or a list of named parts with the flat matrix of `(top+1)^2` values, row `l1` first. Item `l1 * (top+1) + l2` is `M(l1, l2)`, with no unit. A mask equal to 1 gives the unit matrix.

**It fails when:** `top` is above 1023, or `w` is empty, has a value that is not finite, or is negative. The call gives an R error.

### bin_matrix

```r
bin_matrix(m, top, edges, precision = "f64")
```

**In plain words:** It merges the matrix into bands of degrees, so the problem is small and can be solved.

**Inputs:** `m`: the matrix of `mask_coupling`. `top`: at most 1023. `edges`: rising integer bin edges; bin `b` holds the degrees `edges[b]` up to but not including `edges[b+1]`. The last edge is at most `top + 1`.

**Result:** The flat binned matrix of `(len(edges)-1)^2` values. The true spectrum is taken as constant inside a bin.

**It fails when:** `top` is above 1023, `edges` has fewer than 2 items, does not rise strictly or ends above `top + 1`, or `m` has the wrong length. The call gives an R error.

### bin_spectrum

```r
bin_spectrum(c, edges, precision = "f64")
```

**In plain words:** It averages a spectrum over the same bands.

**Inputs:** `c`: a spectrum. `edges`: rising integer bin edges; the last edge is at most the length of `c`.

**Result:** One value for each bin: the mean of `c` over the degrees of the bin, in the unit of `c`.

**It fails when:** `edges` is invalid. The call gives an R error.

### decouple

```r
decouple(k, n, c, std_dev = NULL, precision = "f64")
```

**In plain words:** It solves for the binned spectrum of the sky from the binned spectrum of the masked field.

**Inputs:** `k`: the binned matrix, `n` by `n`, flat, finite. `n`: 1 to 1023. `c`: the binned spectrum of the masked field, `n` values. `std_dev`: optional, one non-negative standard uncertainty for each `c` value.

**Result:** A numeric vector, or with `std_dev` a list with `out` and `uncertainty` with `x` such that `K x = c`, in the unit of `c`. With `std_dev` the result also has the standard deviation of each value: `u(x_i)^2 = sum over j of (K^-1)_ij^2 u(c_j)^2`. `K` is taken as exact.

**It fails when:** `n` is 0 or above 1023, `k` is not finite, a list has the wrong length, or the matrix cannot be solved (condition number above about 6.7e7). In the last case the error names `k`: use wider bins. The call gives an R error.

### decouple_u

```r
decouple(k, n, c, std_dev = sd)
```

**In plain words:** It does the same as `decouple` and also gives the uncertainty of each result.

**Inputs:** As `decouple`, with `std_dev`.

**Result:** A list with `out` and `uncertainty`, the same values as `decouple` and their standard deviations.

**It fails when:** as `decouple`, or `std_dev` is negative or not finite. The call gives an R error.

### apodised_cap

```r
apodised_cap(theta, radius, width, precision = "f64")
```

**In plain words:** It gives the value of a smooth round mask at one colatitude.

**Inputs:** `theta` in `[0, pi]`, `radius` in `(0, pi]` and `width` in `[0, radius]`, all in radians. The cap is centred on the pole.

**Result:** One number with no unit: 1 for `theta <= radius - width`, 0 for `theta >= radius`, and a smooth cosine step between.

**It fails when:** an argument is out of range. The error names it. The call gives an R error.

### apodised_cap_spectrum

```r
apodised_cap_spectrum(radius, width, top, precision = "f64")
```

**In plain words:** It gives `W(l)` of that cap, ready for `mask_coupling`.

**Inputs:** `radius` and `width` as in `apodised_cap`. `top`: at most 1023.

**Result:** A vector, or a list of named parts with `W(l)` for `l = 0` to `top`, ready for `mask_coupling`. The package makes the work buffer.

**It fails when:** `top`, `radius` or `width` is out of range. The call gives an R error.

```r
library(ricemathsht)
print(round(mask_coupling(c(4 * pi, 0, 0), 1), 9))
print(bin_matrix(c(1, 0, 0, 1), 1, c(0, 2)))
print(bin_spectrum(c(1, 3, 5, 7), c(0, 2, 4)))
print(decouple(c(2, 0, 0, 4), 2, c(2, 2)))
print(apodised_cap(0.75, 1, 0.5))
print(round(apodised_cap_spectrum(pi, 0, 2), 9))
```

Output:

```text
[1] 1 0 0 1
[1] 1
[1] 2 6
[1] 1.0 0.5
[1] 0.5
[1] 12.56637  0.00000  0.00000
```


Every function of the Rust crate is in this package. The `_u` forms of the Laplacian, smoothing and `decouple` are the `std_dev` form of the plain function.

## Release notes

Version 0.1.0 adds the R interface for every C operation in both precisions.
It includes array inputs, standard deviations and R errors for rejected input.

[Source folder](https://github.com/ricemath/ricemath-sht/tree/main/r)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
