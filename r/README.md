# ricemathsht for R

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

## Release notes

Version 0.0.0 adds the R interface for every C operation in both precisions.
It includes array inputs, standard deviations and R errors for rejected input.

[Source folder](https://github.com/ricemath/ricemath-sht/tree/main/r)

<!-- user-page -->
