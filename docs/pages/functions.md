# ricemath-sht

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

## In plain words

This library turns a map on a sphere into a short list of smooth wave patterns. It turns the patterns back into a map. The map can show the sky or the Earth. It can also turn the patterns, measure how strong each size of pattern is, and tell how uncertain each result is.

Each language has each function of the C header, except the entries of [language-coverage.md](../language-coverage.md). The Ada crate has the complex spin-field transforms, not the real-field `synthesis`, `analysis` and `synthesis_at`.


**What you can do with it:**

- Build a map on a sphere from its wave pattern coefficients, on a ring grid or at one point: [`synthesis`](#synthesis), [`synthesis_at`](#synthesis_at).
- Find the coefficients of a map that you measured: [`analysis`](#analysis).
- Get the rings and the weights of a grid, and find out how large the work buffers must be: [`gauss_legendre_rings`](#gauss_legendre_rings), [`ring_weights`](#ring_weights), [`scratch_len`](#scratch_len).
- Turn a whole sky, as if you looked from another direction: [`rotate`](#rotate), [`wigner_d`](#wigner_d).
- Find how much power each size of pattern carries: [`power_spectrum`](#power_spectrum).
- Carry measurement errors through each of these steps, with exact formulas: [`synthesis_u`](#synthesis_u), [`analysis_u`](#analysis_u), [`rotate_u`](#rotate_u), [`power_spectrum_u`](#power_spectrum_u).
- Read the guide to [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).
- Work with fields that have a direction, such as the shear of galaxy shapes, on a grid of pixels that all have the same area: [`spin_synthesis`](#spin_synthesis), [`spin_analysis`](#spin_analysis), [`equal_area_rings`](#equal_area_rings).
- Turn a complex value and its variance into an amplitude and a phase with uncertainties: [`polar`](#polar).

**Who uses it:**

- Cosmologists, to study the <abbr title="the faint glow of radio waves that fills the whole sky, left from the early universe">cosmic microwave background</abbr> and to find how its power depends on the size of the pattern.
- Astronomers, to study the shapes of galaxies that gravity bends ([weak lensing](https://en.wikipedia.org/wiki/Weak_gravitational_lensing)). That field has spin 2.
- Geodesists and geophysicists, to describe the gravity field and the magnetic field of the Earth with a few numbers.
- Weather and climate modellers, who keep fields on the globe as <abbr title="numbers that give the weight of each smooth wave pattern on the sphere">spectral coefficients</abbr>.
- Programmers of small devices. The library uses no heap memory and works in <abbr title="a Rust mode for small devices that have no operating system">no_std</abbr> mode.

**Main topics:**

- [Spherical harmonics](https://en.wikipedia.org/wiki/Spherical_harmonics): the smooth wave patterns on a sphere. Each pattern has a degree `l` (how fine it is) and an order `m` (how many waves go round the sphere).
- [Associated Legendre polynomials](https://en.wikipedia.org/wiki/Associated_Legendre_polynomials): the part of each pattern that depends on the latitude. The library computes them in a stable way up to high degree.
- [Spherical coordinate system](https://en.wikipedia.org/wiki/Spherical_coordinate_system): a point on the sphere has a colatitude (the angle from the north pole) and a longitude.
- [Numerical integration](https://en.wikipedia.org/wiki/Numerical_integration): analysis adds up the map with weights. The ring grids differ in the rule: [Gauss–Legendre](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature), [Clenshaw–Curtis](https://en.wikipedia.org/wiki/Clenshaw%E2%80%93Curtis_quadrature), [Fejér](https://en.wikipedia.org/wiki/Fej%C3%A9r_quadrature) and Driscoll–Healy.
- [Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform): the fast way to handle the longitude direction. The library has its own private copy.
- [Wigner D-matrix](https://en.wikipedia.org/wiki/Wigner_D-matrix) and [Euler angles](https://en.wikipedia.org/wiki/Euler_angles): the numbers and the three angles that turn a pattern into the pattern of a rotated sphere.
- [Spectral density](https://en.wikipedia.org/wiki/Spectral_density): the power of the map for each degree. The library calls it the power spectrum, and it is the main summary of a sky map.
- [Spin-weighted spherical harmonics](https://en.wikipedia.org/wiki/Spin-weighted_spherical_harmonics): the patterns for fields that have a direction at each point, such as polarization or shear.
- [HEALPix](https://en.wikipedia.org/wiki/HEALPix): a grid of pixels that all have the same area. The library uses this layout for spin fields.
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): how an error in the input gives an error in the result. All transforms are linear, so the library gives the exact variance.
- [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method): the tests use random trials with a fixed seed to check the uncertainty of the power spectrum.

**A small example.** A grid with two Gauss–Legendre rings has the colatitude cosines `+1/sqrt(3)` and `-1/sqrt(3)`. Each ring has the weight 1. This code, from the doc test of [`gauss_legendre_rings`](#gauss_legendre_rings), checks the first ring:

```rust
use ricemath_sht::gauss_legendre_rings;
let (mut z, mut w) = ([0.0_f64; 2], [0.0; 2]);
gauss_legendre_rings(&mut z, &mut w).unwrap();
assert!((z[0] - (1.0_f64 / 3.0).sqrt()).abs() < 1e-15);   // 0.57735...
assert!((w[0] - 1.0).abs() < 1e-15);
```

A second example, from the doc test of [`power_spectrum_u`](#power_spectrum_u): one coefficient `2.0` with the standard deviation `0.5` gives the power `4.0`, the standard uncertainty `2.0` and the noise bias `0.25`.

![A sphere with rings of constant colatitude. Each ring holds samples at equal longitude steps.](../images/sht-ring-grid.svg)

## Words to know

- [Spherical harmonic](https://en.wikipedia.org/wiki/Spherical_harmonics): one smooth wave pattern on the sphere. The set of all patterns up to a top degree can describe any smooth map.
- **Degree** `l` and **order** `m`: `l` tells how fine the pattern is, and `m` (from `-l` to `l`) tells how many waves go round the sphere. The library keeps the orders `m >= 0` of a real map, because the negative orders follow from [complex conjugate](https://en.wikipedia.org/wiki/Complex_conjugate) symmetry.
- **Top degree** `top`: the largest degree that a call uses.
- **Coefficient**: the weight of one pattern in the map. A coefficient is a [complex number](https://en.wikipedia.org/wiki/Complex_number), and the library stores it as `Complex { re, im }`.
- **Synthesis**: building the map from the coefficients. **Analysis**: finding the coefficients from the map.
- **Ring**: all pixels that have the same colatitude. The library gives each ring a cosine of its colatitude and a weight.
- **Colatitude** and **longitude**: the angle from the north pole, and the angle round the polar axis. Both are in [radians](https://en.wikipedia.org/wiki/Radian).
- [Quadrature](https://en.wikipedia.org/wiki/Quadrature_(mathematics)): adding up samples with weights to find an integral. The weights come from the ring grid.
- **Gauss–Legendre**, **Clenshaw–Curtis**, **Fejér** and **Driscoll–Healy**: four rules to place the rings and the weights. Gauss–Legendre needs the fewest rings. The other three put the rings at equal angle steps. They are the <abbr title="grids whose rings have equal steps in colatitude">equiangular</abbr> grids.
- [Condon–Shortley phase](https://en.wikipedia.org/wiki/Condon%E2%80%93Shortley_phase): a sign `(-1)^m` that the library puts in front of each Legendre function. It is a convention.
- **Orthonormal**: the patterns are [orthonormal](https://en.wikipedia.org/wiki/Orthonormality). Each has the size 1, and any two are at a right angle to each other.
- [Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) (FFT): the fast way to turn samples along a ring into waves.
- **Wigner d-matrix**: the table of numbers `d^l_ab(beta)` for degree `l` that tells how a pattern changes when you tilt the sphere by the angle `beta`.
- **Power spectrum**: for each degree `l`, the mean squared size of the coefficients of that degree, called `C_l`. See [spectral density](https://en.wikipedia.org/wiki/Spectral_density).
- **Spin**: an integer that says how a field turns with the local axes. Spin 0 is an ordinary number at each point. The library accepts spin from -2 to 2.
- **Equal-area grid**: a pixel grid where all pixels have the same area. See [HEALPix](https://en.wikipedia.org/wiki/HEALPix). `n_side` sets its size.
- **Standard uncertainty** `std_dev`: the [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) of the error of one input value.
- [Variance](https://en.wikipedia.org/wiki/Variance) and [covariance](https://en.wikipedia.org/wiki/Covariance): the square of the standard uncertainty, and a number that tells whether two errors move together. `ComplexVariance` holds the variances of the real and the imaginary part and their covariance.
- **Noise bias**: the amount that noise adds to the power on the average. The library subtracts nothing. It reports the bias.
- [Cosmic variance](https://en.wikipedia.org/wiki/Cosmic_variance): the error that comes from having only one sky. The library does not include it in its uncertainties.
- **Scratch buffer**: work memory that you give to a function. The library never allocates memory itself.
- [Floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) types `f32` and `f64`: the [single](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [double](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) precision numbers. Each function accepts both.
- [Underflow](https://en.wikipedia.org/wiki/Arithmetic_underflow): a number so small that the computer rounds it to zero. The Legendre code avoids it with a separate exponent.
- [Recurrence relation](https://en.wikipedia.org/wiki/Recurrence_relation): a rule that gives the next value from the values before it. The library uses recurrences in the degree.
- [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method): repeated steps that find where a function is zero. The Gauss–Legendre rings use it.
- [Amplitude](https://en.wikipedia.org/wiki/Amplitude) and [phase](https://en.wikipedia.org/wiki/Phase_(waves)): the size and the angle of a complex number written in [polar form](https://en.wikipedia.org/wiki/Polar_coordinate_system).

## How the parts fit together

The two main objects are a list of **coefficients** and a **map** on a ring grid. Most calls move data from one to the other, or read one of them.

![A map of the functions. Coefficients and a map are joined by synthesis and analysis. Other functions give the rings, the Legendre functions, rotations, power and spin fields.](../images/sht-call-map.svg)

- **Rings and grids.** [`gauss_legendre_rings`](#gauss_legendre_rings) and [`ring_weights`](#ring_weights) give the colatitude cosines and the weights of a ring grid. The transforms call them for you. Call them yourself only when you need the rings. [`scratch_len`](#scratch_len) tells how large the work buffer of a transform must be.
- **Shape functions.** [`legendre_column`](#legendre_column) and [`legendre_value`](#legendre_value) give the latitude part of each pattern. [`synthesis`](#synthesis) and [`analysis`](#analysis) use them.
- **Storage.** [`coefficient_index`](#coefficient_index) tells where the coefficient of degree `l` and order `m` is in the array. The picture below shows the order.
- **Transforms.** The usual order is: choose a `Grid` (a ring family, a ring count and a longitude count), ask [`scratch_len`](#scratch_len) for the buffer size, then call [`analysis`](#analysis) on a measured map or [`synthesis`](#synthesis) on coefficients. [`synthesis_at`](#synthesis_at) gives one point and needs no grid.
- **After analysis.** Use [`power_spectrum`](#power_spectrum) to summarize the map. Use [`rotate`](#rotate) to look at the same sky in another frame.
- **Uncertainty.** Each function with a `_u` ending gives the same values as the plain function and adds the uncertainty: [`synthesis_u`](#synthesis_u), [`analysis_u`](#analysis_u), [`rotate_u`](#rotate_u), [`power_spectrum_u`](#power_spectrum_u), [`spin_synthesis_u`](#spin_synthesis_u), [`spin_analysis_u`](#spin_analysis_u). Use [`polar`](#polar) on one coefficient to get an amplitude and a phase with uncertainties.
- **Spin fields.** These use a different layout. [`equal_area_rings`](#equal_area_rings) and [`equal_area_pixels`](#equal_area_pixels) describe the grid. [`spin_synthesis`](#spin_synthesis) and [`spin_analysis`](#spin_analysis) are the transforms. [`spin_analysis_refined`](#spin_analysis_refined) repeats the analysis to lower its error. [`spin_coefficient_index`](#spin_coefficient_index) and [`spin_scratch_len`](#spin_scratch_len) give the storage rules.
- **Which to use instead of which.** For a real map use `synthesis` and `analysis`. For a field with spin, or a map in equal-area pixels, use the `spin_*` functions. A test checks that spin 0 agrees with the scalar transform. The storage differs: the spin functions keep all orders from `-top` to `top`.

![The storage order of the coefficients for top degree 2. Order first, then degree.](../images/sht-coefficient-order.svg)

![The 12 pixels of the equal-area grid with n_side = 1, in three rings of four pixels.](../images/sht-equal-area-rings.svg)

## Use from JavaScript

The package `@ricemath/sht` runs these functions as WebAssembly in Node.js and in a browser. Its user page [wasm/js/README.md](../../wasm/js/README.md) lists each function with its inputs, units, errors and one example with its real output. The gate builds the package and runs its Node tests. A function that the package cannot offer is named on that page with the reason.

## Vector, Wigner and mask functions in other languages

The C library, C#, Java and Python have the vector functions (`vector_synthesis`, `gradient_field`, `vector_analysis`, `divergence`, `vertical_curl`, `laplacian`, `inverse_laplacian`, `gaussian_smooth` and their `_u` forms), the Wigner functions (`wigner_3j`, `wigner_3j_range`, `wigner_3j_all`, `clebsch_gordan`, `gaunt`) and the mask functions (`mask_coupling`, `bin_matrix`, `bin_spectrum`, `decouple`, `decouple_u`, `apodised_cap`, `apodised_cap_spectrum`).
MATLAB (`matlab/`) and the Excel XLL add-in (`excel-xll/`) have them too, with the `_u` forms. The JavaScript package (`wasm/`) and the Excel add-in (`excel/`) have them too, with the same names in camel case (for example `wigner3jAll`, and `SHT.WIGNER_3J_ALL` in Excel). A `_u` form is the option `stdDev` in JavaScript and a function with the suffix `_U` in Excel (`LAPLACIAN_U`, `INVERSE_LAPLACIAN_U`, `GAUSSIAN_SMOOTH_U`, `DECOUPLE_U`). The work-size functions are not offered there: the package finds the size inside each call.
Each language page has the inputs, the units, the result and the errors.
A plain call comes first. Options such as `iterations` and `std_dev` come after it.
For example, in Python, `gaunt(0, 0, 0, 0, 0, 0)` returns `0.282094791774...`, and `wigner_3j(1, 1, 0, 0, 0, 0)` returns `-0.57735026919...`. The Python tests check both values.

## Types and constants

- `Complex<T>`: a complex number with the fields `re` and `im`. It has `ZERO`, `new`, and the operators `+`, `-` and `*`.
- `ComplexVariance<T>`: the variance of `re`, the variance of `im` and the `covariance` of one complex output. `ComplexVariance::ZERO` means no uncertainty.
- `Polar<T>`: the result of [`polar`](#polar): `amplitude`, `amplitude_std_dev`, `phase` and `phase_std_dev`.
- `Rings`: the ring family and the ring count: `GaussLegendre(n)`, `ClenshawCurtis(n)`, `Fejer(n)` or `DriscollHealy(n)`.
- `Grid`: a `Rings` value and the number of `longitudes` on each ring.
- `RefineBuffers`: the three work buffers of [`spin_analysis_refined`](#spin_analysis_refined).
- `Error`: why a call failed. `InvalidInput` names the argument and the broken rule. `Length` names a slice with the wrong length. `Overflow` and `Write` are also defined.
- `Float`: the sealed trait that `f32` and `f64` implement.
- `MAX_DEGREE`: 16384. It is the largest degree of the Legendre functions and of the scalar transforms. The rotation functions stop at 1024. The spin functions stop at 4096.

## Number types

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds its result one time; a generic function takes it as `name::<f32>`. The form `name_u` takes measured numbers with their uncertainty. The form `name_ratio` takes integers and exact ratios. Its result is exact when the list gives a formula: then it is an exact `Fraction`. Otherwise it is the `f64` result, rounded one time. A 64-bit integer that `f64` cannot hold (above 2^53) is an error, not a rounded value. The list of all forms is in `docs/number-forms.tsv`.

Examples: `legendre_value(1, 2, 0.5)` gives `-0.33452327177864455`. `legendre_value::<f32>(1, 2, 0.5)` gives `-0.33452326`. `legendre_value_ratio(1, 2, (1, 2))` gives `-0.33452327177864455`. `laplacian_u` with `top = 1`, `radius = 1.0`, and `std_dev = [1.0]` gives `uncertainty[1].re = 4.0`.

## Grids and rings

### gauss_legendre_rings

**In plain words:** It gives the rings of a grid that is best for adding up a function on a sphere. For each ring it gives the cosine of the colatitude and a weight. You need it when you want the grid of a Gauss–Legendre transform.

**Sources:** `gauss_legendre_rings`: method in docs/methods/quadrature.md#gauss_legendre_rings; incomplete: Newton iteration on the Legendre polynomial; no source is named in the code.

**Inputs:** `cosines`: an output slice with one item for each ring, 1 to 65535 items. `weights`: an output slice with the same length. Both can be `f32` or `f64`.

**Result:** The cosines of the colatitudes, from the north pole to the south pole, and the weight of each ring. The weights add up to 2.

**It fails when:** `cosines` is empty or has more than 65535 items. `weights` has another length than `cosines`. Both give a `Length` error.

**Method:** Newton's method on the Legendre polynomial of degree `n`, computed in `f64` for both types.

**More detail:** A weighted sum of a polynomial over these rings gives its exact integral from -1 to 1, as long as the degree of the polynomial is below `2 n`, where `n` is the number of rings. This is [Gauss–Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature). It uses fewer rings than the other families for the same top degree. The two halves of the grid mirror each other and have the same bits. The work grows with `n * n`.

**How it fits:** [`ring_weights`](#ring_weights) calls it for `Rings::GaussLegendre`. [`synthesis`](#synthesis) and [`analysis`](#analysis) use the rings that it gives.

### ring_weights

**In plain words:** It gives the rings and the weights for any of the four grid families. You need it when you want to see or reuse the rings that a transform uses.

**Sources:** `ring_weights`: method in docs/methods/rings.md#ring_weights; Driscoll 1994 (algorithm; not read; locator missing); incomplete: quadrature weights; Driscoll and Healy 1994 is named but not read.

**Inputs:** `rings`: a `Rings` value with the ring count, 1 to 65535 (at least 2 for Clenshaw–Curtis). `cosines` and `weights`: output slices, each with exactly that many items.

**Result:** The cosines of the colatitudes, from north to south, and the weights. The weights add up to 2.

**It fails when:** The ring count is outside 1 to 65535, or below 2 for Clenshaw–Curtis (it names `rings`). `cosines` or `weights` has a length that differs from the ring count (a `Length` error). Both buffers stay unchanged after an error.

**Method:** Sums of cosines for Clenshaw–Curtis, Fejér and Driscoll–Healy, and [`gauss_legendre_rings`](#gauss_legendre_rings) for Gauss–Legendre.

**More detail:** Clenshaw–Curtis puts rings at the angles `pi*j/(n-1)`, with both poles. Fejér puts them at `pi*(j+1/2)/n`, with no pole. Driscoll–Healy puts them at `pi*j/n`, with the north pole only. See [Clenshaw–Curtis quadrature](https://en.wikipedia.org/wiki/Clenshaw%E2%80%93Curtis_quadrature) and [Fejér quadrature](https://en.wikipedia.org/wiki/Fej%C3%A9r_quadrature). These three rules integrate polynomials in the cosine through degree `n - 1`. Odd Driscoll–Healy counts use the interpolatory rule on the same nodes. The computation uses `f64` for both types and takes O(n^2) work with no allocation.

**How it fits:** It is the ring step of [`synthesis`](#synthesis) and [`analysis`](#analysis). It calls [`gauss_legendre_rings`](#gauss_legendre_rings) for that family.

### scratch_len

**In plain words:** It tells how many work slots a transform needs for a given grid and top degree. Call it before you make the scratch buffer. It is a method of `Grid`.

**Sources:** `Grid::scratch_len`: method in docs/methods/transform.md#gridscratch_len; complete.

**Inputs:** `self`: a `Grid` (a ring family with its ring count, and the number of longitudes). `top`: the top degree, at most `MAX_DEGREE`.

**Result:** The number of real slots, `2*rings + top+1 + 2*n + 4*next_power_of_two(2*n-1)`, where `n` is the number of longitudes. The same number serves for all transforms, with or without uncertainty.

**It fails when:** `top` or the grid is not supported. Gauss–Legendre needs at least `top+1` rings. The other families need at least `2*(top+1)` rings. Each grid needs at least `2*top+1` longitudes. Ring and longitude counts are at most 65535. The error names `top` or `grid`.

**Method:** A closed formula, with no loop.

**More detail:** The buffer holds the ring cosines and weights, one column of Legendre values, and the space for the private [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) along a ring. The doc test checks that a grid of one Gauss–Legendre ring and one longitude at top degree 0 needs 9 slots.

**How it fits:** Give a buffer of at least this length to [`synthesis`](#synthesis), [`analysis`](#analysis), [`synthesis_u`](#synthesis_u) or [`analysis_u`](#analysis_u). The spin functions use [`spin_scratch_len`](#spin_scratch_len) instead.

## Shape functions

### legendre_column

**In plain words:** It gives the latitude part of the wave patterns of one order, for many degrees at once. You need it to build your own transform or to check a pattern.

**Sources:** `legendre_column`: method in docs/methods/legendre.md#legendre_column; Schaeffer 2013 (algorithm; not read; locator missing); incomplete: recurrence and exponent scaling described, but no source was read; the named paper (Schaeffer 2013) was not read.

**Inputs:** `m`: the order, at most 16384. `cosine`: the cosine of the colatitude, finite and in [-1, 1]. `out`: an output slice, not empty. It must not reach a degree above 16384.

**Result:** `out[i]` is the value for degree `m + i`, with unit norm and the Condon–Shortley sign.

**It fails when:** `cosine` is not finite or outside [-1, 1] (names `cosine`). `m` is above 16384 (names `m`). `out` reaches a degree above 16384 (names `out`). `out` is empty (a `Length` error naming `out`). `out` stays unchanged after an error.

**Method:** An upward three-term recurrence in the degree, run in `f64` with a separate exponent.

**More detail:** The value is `(-1)^m sqrt((2 l + 1) / (4 pi) (l - m)! / (l + m)!) P_l^m(cosine)`, where `P_l^m` is an [associated Legendre polynomial](https://en.wikipedia.org/wiki/Associated_Legendre_polynomials). The start value is far below the smallest `f64` for a large order. The code keeps a count of powers of 2^256 next to the value, so the recurrence stays stable to degree 4096 and beyond. A value below the range of `f64` gives 0.

**How it fits:** [`synthesis`](#synthesis) and [`analysis`](#analysis) read these columns for each ring. [`legendre_value`](#legendre_value) gives one item without a buffer.

### legendre_value

**In plain words:** It gives one value of the latitude part of one wave pattern. You need it when you want one degree, not a whole column.

**Sources:** `legendre_value`: same method as `legendre_column`; incomplete: same method as `legendre_column`, which is open.

**Inputs:** `m`: the order, at most 16384. `degree`: from `m` to 16384. `x`: the cosine of the colatitude, finite and in [-1, 1].

**Result:** The orthonormal associated Legendre function of order `m` and degree `degree` at `x`.

**It fails when:** `degree` is below `m` or above 16384 (names `degree`). `x` is not finite or outside [-1, 1] (names `x`). `m` is above 16384 (names `m`).

**Method:** The same recurrence as [`legendre_column`](#legendre_column), keeping only the last value.

**More detail:** The result is the last item of `legendre_column(m, x, out)` when `out.len() == degree - m + 1`. It needs no buffer. The cost grows with `degree`, so for many degrees of one order, [`legendre_column`](#legendre_column) is cheaper. The doc test checks that order 1 and degree 1 at `x = 0` gives about -0.3455.

**How it fits:** [`synthesis_at`](#synthesis_at) calls it for each coefficient. For several degrees at once use [`legendre_column`](#legendre_column).

## Coefficients and transforms of real maps

### coefficient_index

**In plain words:** It tells where the coefficient of one degree and one order sits in the coefficient array. You need it to read or write a single coefficient.

**Sources:** `coefficient_index`: method in docs/methods/transform.md#coefficient_index; complete.

**Inputs:** `top`: the top degree, at most `MAX_DEGREE`. `l`: the degree, at most `top`. `m`: the order, at most `l`.

**Result:** The index in the array. The array holds `(top+1)*(top+2)/2` items. Order zero comes first (degrees 0 to `top`), then order 1, and so on.

**It fails when:** `top` is above `MAX_DEGREE`, `l` is above `top`, or `m` is above `l`. The error names `top`, `l` or `m`.

**Method:** A closed formula for the order-first triangle.

**More detail:** Only the orders `m >= 0` are stored. A real map has coefficients for negative orders that follow from the conjugate of the positive ones. The order-zero coefficients must be real (their imaginary part is zero). The doc test checks that `coefficient_index(2, 2, 1)` is 4, as in the picture in [How the parts fit together](#how-the-parts-fit-together). The spin functions store both signs of the order, so they use [`spin_coefficient_index`](#spin_coefficient_index).

**How it fits:** All real-map functions use this layout: [`synthesis`](#synthesis), [`analysis`](#analysis), [`rotate`](#rotate) and [`power_spectrum`](#power_spectrum). For complex spin fields see [`spin_coefficient_index`](#spin_coefficient_index).

### synthesis_at

**In plain words:** It gives the value of the map at one point on the sphere, from the coefficients. You need it for a single location. For a whole grid use `synthesis`.

**Sources:** `synthesis_at`: method in docs/methods/transform.md#synthesis_at; Schaeffer 2013 (algorithm; not read; locator missing); incomplete: Schaeffer 2013 is named but not read.

**Inputs:** `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree. `longitude`: finite, in radians. `cosine`: the cosine of the colatitude, finite and in [-1, 1].

**Result:** The real value `a_l0 Y_l0 + 2 Re(a_lm Y_lm)`, summed over all degrees and the positive orders.

**It fails when:** `top` or `coefficients` is invalid (a wrong length, a value that is not finite, or an order-zero item with an imaginary part). `longitude` is not finite. `cosine` is not finite or outside [-1, 1].

**Method:** A direct sum over all coefficients, with [`legendre_value`](#legendre_value) for the latitude part and a running phase for the longitude part.

**More detail:** The factor 2 appears because the negative orders of a real map add the same amount as the positive orders. The sum has one term for each coefficient, and each term costs a Legendre evaluation, so this is a tool for a few points. The doc test checks that the coefficient 1 of degree 0 gives 0.2821 at any point, which is `1 / sqrt(4 pi)`.

**How it fits:** It gives the same value that [`synthesis`](#synthesis) would write at that point on a grid. [`legendre_value`](#legendre_value) is its building block.

### synthesis

**In plain words:** It builds a map from coefficients on a ring grid. You need it to see the sky or the field that your coefficients describe.

**Sources:** `synthesis`: method in docs/methods/transform.md#synthesis; Driscoll 1994 (algorithm; not read; locator missing); Schaeffer 2013 (algorithm; not read; locator missing); incomplete: Driscoll and Healy 1994 and Schaeffer 2013 are named but not read.

**Inputs:** `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree, at most `MAX_DEGREE`. `grid`: a `Grid`. `map`: an output slice with `rings * longitudes` items. `scratch`: at least [`scratch_len`](#scratch_len) items.

**Result:** The real map, ring by ring from the north. Ring sample `j` has the longitude `2 pi j / longitudes`.

**It fails when:** `coefficients`, `top`, `grid`, `map` or `scratch` has a wrong length or value. A Gauss–Legendre grid needs `top+1` rings or more. The other families need `2*(top+1)` rings or more. Each grid needs `2*top+1` longitudes or more. All counts are at most 65535. `map` stays unchanged after a check error.

**Method:** For each ring, a sum over the degrees for each order, then a private fast Fourier transform along the longitude.

**More detail:** The result at a point is the sum over all degrees `l` and orders `m` of the coefficient times the spherical harmonic, in the real form of [`synthesis_at`](#synthesis_at). The longitude direction is a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series), so the [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) does it quickly. The work is O(rings^2 + rings*top^2 + rings*n log n), where `n` is the number of longitudes. The test suite checks that [`analysis`](#analysis) of the result returns the coefficients.

**How it fits:** It is the inverse of [`analysis`](#analysis). It needs the rings of [`ring_weights`](#ring_weights) and the columns of [`legendre_column`](#legendre_column). Use [`synthesis_u`](#synthesis_u) to add uncertainties.

### analysis

**In plain words:** It finds the coefficients of a map that you measured on a ring grid. You need it to learn which wave patterns the map holds.

**Sources:** `analysis`: method in docs/methods/transform.md#analysis; Driscoll 1994 (algorithm; not read; locator missing); Schaeffer 2013 (algorithm; not read; locator missing); incomplete: Driscoll and Healy 1994 and Schaeffer 2013 are named but not read.

**Inputs:** `map`: `rings * longitudes` finite values, ring by ring from the north. `grid`: a `Grid`. `top`: the top degree, at most `MAX_DEGREE`. `coefficients`: an output slice with `(top+1)*(top+2)/2` items. `scratch`: at least [`scratch_len`](#scratch_len) items.

**Result:** The complex coefficients for orders `m >= 0` in the order of [`coefficient_index`](#coefficient_index).

**It fails when:** `map`, `top`, `grid`, `coefficients` or `scratch` has a wrong length or value. A value of `map` that is not finite names `map`. The grid rules are those of [`synthesis`](#synthesis). The coefficients stay unchanged after a check error.

**Method:** A fast Fourier transform along each ring, then a sum over the rings with the ring weights of [`ring_weights`](#ring_weights).

**More detail:** Each coefficient is an integral of the map against a spherical harmonic. The library replaces the integral with a weighted sum over the rings and an even sum over the longitudes. This works well for a map that holds no pattern above the top degree. The ring family sets how many rings are needed. The work is O(rings^2 + rings*top^2 + rings*n log n).

**How it fits:** It is the inverse of [`synthesis`](#synthesis). Pass the result to [`power_spectrum`](#power_spectrum) or [`rotate`](#rotate). Use [`analysis_u`](#analysis_u) to carry measurement errors into the coefficients.

### synthesis_u

**In plain words:** It builds the map like `synthesis` and also gives the uncertainty of each map value. You need it when your coefficients have known errors.

**Sources:** `synthesis_u`: same method as `synthesis`; incomplete: same method as `synthesis`, which is open.

**Inputs:** The inputs of [`synthesis`](#synthesis), and `std_dev`: one non-negative value for all parts, or `2 * (top+1)*(top+2)/2` values that give the real and the imaginary part of each coefficient in turn. `uncertainty`: an output slice with the length of the map.

**Result:** The map, with the same bits as [`synthesis`](#synthesis), and the standard uncertainty of each map value.

**It fails when:** [`synthesis`](#synthesis) fails, or `std_dev` has a negative or non-finite value or a wrong length, or `uncertainty` has a wrong length. The outputs stay unchanged after a check error.

**Method:** Exact variance of a linear map: the squares of the kernels, ring by ring, with the squares of the Fourier kernel at doubled frequencies.

**More detail:** The errors of the coefficients are independent, and the stored real and imaginary parts have independent errors. The imaginary order-zero entries have no effect. Because the map is linear in the coefficients, the variance is exact. See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A negative variance that comes from rounding is set to zero. The work for the squares is O(rings*top^2) for the Legendre part.

**How it fits:** It gives the values of [`synthesis`](#synthesis) plus the errors. For the other direction see [`analysis_u`](#analysis_u).

### analysis_u

**In plain words:** It finds the coefficients like `analysis` and also gives the uncertainty of each one. You need it when your map values have known errors.

**Sources:** `analysis_u`: same method as `analysis`; incomplete: same method as `analysis`, which is open.

**Inputs:** The inputs of [`analysis`](#analysis), and `std_dev`: one non-negative value for all samples, or one value for each map sample. `variance`: an output slice of `ComplexVariance` with `(top+1)*(top+2)/2` items.

**Result:** The coefficients, with the same bits as [`analysis`](#analysis), and for each one the variance of the real part, the variance of the imaginary part and their covariance.

**It fails when:** [`analysis`](#analysis) fails, or `std_dev` has a negative or non-finite value or a wrong length, or `variance` has a wrong length. The outputs stay unchanged after a check error.

**Method:** Exact variance of a linear map, with the same squared-kernel method as [`synthesis_u`](#synthesis_u).

**More detail:** The errors of different samples are independent. The covariance of a coefficient is bounded by the product of its two standard uncertainties. A negative variance from rounding is set to zero. The work for the Legendre squares is O(rings*top^2). To get an amplitude and a phase with uncertainties from one coefficient, pass its value and variance to [`polar`](#polar).

**How it fits:** It is the uncertainty form of [`analysis`](#analysis). Feed its output to [`polar`](#polar).

## Rotation and power

### wigner_d

**In plain words:** It gives the table of numbers that says how the patterns of one degree mix when you tilt the sphere. You need it to build a rotation of your own.

**Sources:** `wigner_d`: method in docs/methods/rotation.md#wigner_d; Goldberg 1967 (formula; not read; locator missing); incomplete: Goldberg 1967 is named but not read; the recurrence is not derived.

**Inputs:** `l`: the degree, at most 1024. `beta`: the tilt angle in radians, finite. `out`: an output slice with exactly `(2*l+1)^2` items.

**Result:** The matrix `d^l_ab(beta)` in row order, with both orders `a` and `b` from `-l` to `l`. Each row has unit norm.

**It fails when:** `l` is above 1024, `beta` is not finite, or `out` has another length than `(2*l+1)^2`. The error names `l`, `beta` or `out`. `out` stays unchanged after a check error.

**Method:** A scaled three-term recurrence that runs inward from both ends of each row and joins near `b = a cos(beta)`.

**More detail:** This is the middle factor of the [Wigner D-matrix](https://en.wikipedia.org/wiki/Wigner_D-matrix). The full rotation by the three [Euler angles](https://en.wikipedia.org/wiki/Euler_angles) `alpha`, `beta` and `gamma` is `D_ab = exp(-i a alpha) d_ab(beta) exp(-i b gamma)`. Work and output size are O(l^2). At degree 1024, sampled row products and closed endpoint values had a largest absolute error below 5.2e-13 in `f64` and 3.0e-5 in `f32`. These checks sample pairs of rows. They do not bound every entry.

**How it fits:** [`rotate`](#rotate) calls it once for each degree. Use it alone when you need the matrix itself.

### rotate

**In plain words:** It turns a whole sky to a new orientation. You need it when you move from one coordinate frame to another, for example from the frame of the Earth to the frame of the sky.

**Sources:** `rotate`: method in docs/methods/rotation.md#rotate; Goldberg 1967 (formula; not read; locator missing); incomplete: Goldberg 1967 is named but not read; the rotation law is not derived.

**Inputs:** `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items, changed in place. `top`: the top degree, at most 1024. `alpha`, `beta`, `gamma`: the three angles in radians, each finite. `scratch`: at least `(2*top+1)^2 + 2*(top+1)` real items.

**Result:** The coefficients of the rotated map, written over the input.

**It fails when:** `coefficients`, `top`, an angle or `scratch` is invalid. The error names the argument. The coefficients stay unchanged after a check error.

**Method:** For each degree, multiplication by the Wigner D-matrix from [`wigner_d`](#wigner_d).

**More detail:** A rotation does not mix degrees, so each degree uses only its own coefficients. The size of the pattern of each degree stays the same, so [`power_spectrum`](#power_spectrum) does not change. A turn by `-gamma`, `-beta`, `-alpha` restores the first coefficients, and the tests check this. The work is O(top^3). The rotation follows the convention `D_ab = exp(-i a alpha) d_ab(beta) exp(-i b gamma)`.

**How it fits:** Get the coefficients from [`analysis`](#analysis), rotate them, and call [`synthesis`](#synthesis) to see the new map. [`rotate_u`](#rotate_u) adds the uncertainty.

### rotate_u

**In plain words:** It rotates like `rotate` and also gives the uncertainty of each rotated coefficient. You need it when your coefficients have errors.

**Sources:** `rotate_u`: same method as `rotate`; incomplete: same method as `rotate`, which is open.

**Inputs:** The inputs of [`rotate`](#rotate), and `std_dev`: one non-negative value, or interleaved real and imaginary values for all coefficients. `uncertainty`: an output slice of `ComplexVariance` with one item for each coefficient.

**Result:** The rotated coefficients, with the same bits as [`rotate`](#rotate), and for each the variance of its real part, the variance of its imaginary part and the covariance.

**It fails when:** [`rotate`](#rotate) fails, or `std_dev` or `uncertainty` is invalid. Coefficients and uncertainty stay unchanged after a check error.

**Method:** Exact variance of a linear map, from the real and imaginary kernels of the rotation.

**More detail:** The errors of the stored real and imaginary parts are independent. The coefficients of negative orders follow from conjugate symmetry and are not independent errors, so the variance uses the full real-map kernel. The imaginary order-zero deviations have no effect. Order-zero coefficients have no imaginary variance and no covariance. The tests compare the variances with independent sums over a basis.

**How it fits:** It is the uncertainty form of [`rotate`](#rotate).

### power_spectrum

**In plain words:** It finds how strong the map is at each size of pattern. You need it to summarize a map in one curve, as is common for the sky.

**Sources:** `power_spectrum`: method in docs/methods/rotation.md#power_spectrum; complete.

**Inputs:** `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree. `out`: an output slice with `top+1` items.

**Result:** `out[l]` is `C_l = (|a_l0|^2 + 2 sum over m>0 of |a_lm|^2) / (2*l+1)`, the mean squared coefficient of degree `l`.

**It fails when:** `top` is above `MAX_DEGREE`, `coefficients` is invalid, or `out` does not have `top+1` items. The error names `top`, `coefficients` or `out`. `out` stays unchanged after a check error.

**Method:** A sum of the squared coefficients of each degree, divided by the number of orders `2*l+1`.

**More detail:** The factor 2 counts the negative orders of a real map. The division makes `C_l` independent of how many orders a degree has, so you can compare degrees. The sum runs in `f64`. For one coefficient of value 2.0 at degree 0 the result is 4.0, as the doc test shows. The result does not change under [`rotate`](#rotate).

**How it fits:** Get the coefficients from [`analysis`](#analysis). [`power_spectrum_u`](#power_spectrum_u) adds the uncertainty and the noise bias.

### power_spectrum_u

**In plain words:** It finds the power spectrum like `power_spectrum`, and also gives its uncertainty and the bias that noise adds. You need it when you measure a sky with noise.

**Sources:** `power_spectrum_u`: same method as `power_spectrum`; complete.

**Inputs:** The inputs of [`power_spectrum`](#power_spectrum), and `std_dev`: one non-negative value, or interleaved real and imaginary values for all coefficients. `uncertainty` and `noise_bias`: output slices with `top+1` items each.

**Result:** The power, its standard uncertainty by the first derivative, and the noise bias, for each degree.

**It fails when:** [`power_spectrum`](#power_spectrum) fails, or `std_dev`, `uncertainty` or `noise_bias` is invalid. All outputs stay unchanged after a check error.

**Method:** First-order propagation of the errors of the coefficients through the squared sum, and the exact mean of the squared noise.

**More detail:** The power is not a linear function of the coefficients, so the uncertainty is the first-derivative (linear) estimate. A fixed-seed [Monte Carlo](https://en.wikipedia.org/wiki/Monte_Carlo_method) test checks it. The noise bias is exact for zero-mean noise with the given variances. [Cosmic variance](https://en.wikipedia.org/wiki/Cosmic_variance) is separate, and these outputs do not include it. The doc test uses one coefficient 2.0 with deviation 0.5 and gets the power 4.0, the uncertainty 2.0 and the bias 0.25.

**How it fits:** It gives the values of [`power_spectrum`](#power_spectrum) plus the errors. Use [`analysis_u`](#analysis_u) or [`rotate_u`](#rotate_u) for the coefficients and their errors.

## Spin fields and the equal-area grid

### spin_value

**In plain words:** It gives one value of the spin-weighted pattern of one degree and order. You need it to check one pattern of a field with spin.

**Sources:** `spin_value`: method in docs/methods/spin.md#spin_value; Goldberg 1967 (formula; not read; locator missing); incomplete: Goldberg 1967 is named but not read; the function is not derived.

**Inputs:** `spin`: from -2 to 2. `m`: the order, as an integer, with `|m|` at most 4096. `degree`: from `max(|m|, |spin|)` to 4096. `theta`: the colatitude in radians, finite.

**Result:** The value without the factor `e^(i m phi)`.

**It fails when:** `spin`, `m` or `theta` is invalid, or `degree` is below `max(|m|, |spin|)` or above 4096. The error names the argument.

**Method:** The same scaled recurrence as [`spin_column`](#spin_column), keeping the last value.

**More detail:** The spin-weighted function is `(-1)^s sqrt((2l+1)/(4 pi)) d^l_(m,-s)(theta) e^(i m phi)`, where `s` is the spin. See [spin-weighted spherical harmonics](https://en.wikipedia.org/wiki/Spin-weighted_spherical_harmonics). It is the last item of `spin_column` for the same arguments and needs no buffer. For spin 0, order 0 and degree 0 the value is `1 / sqrt(4 pi)`, which is 0.2821.

**How it fits:** [`spin_column`](#spin_column) gives many degrees at once. [`spin_synthesis`](#spin_synthesis) and [`spin_analysis`](#spin_analysis) use these patterns.

### spin_column

**In plain words:** It gives the spin-weighted patterns of one order for many degrees at once. You need it to build a transform of your own for fields with spin.

**Sources:** `spin_column`: same method as `spin_value`; incomplete: same method as `spin_value`, which is open.

**Inputs:** `spin`: from -2 to 2. `m`: the order, with `|m|` at most 4096. `theta`: the colatitude in radians, finite. `out`: an output slice, not empty, that does not reach a degree above 4096.

**Result:** `out[i]` is the value for the degree `max(|m|, |spin|) + i`, without the factor `e^(i m phi)`.

**It fails when:** `spin`, `m` or `theta` is invalid, `out` is empty (a `Length` error), or `out` reaches a degree above 4096. `out` stays unchanged after an error.

**Method:** A scaled three-term recurrence in the degree.

**More detail:** The recurrence is scaled, so large orders do not underflow. The first degree is the larger of `|m|` and `|spin|`, because a pattern of lower degree does not exist. The doc test checks that spin 3 gives an error, because the spin must be in -2 to 2.

**How it fits:** [`spin_value`](#spin_value) gives one item. The spin transforms [`spin_synthesis`](#spin_synthesis) and [`spin_analysis`](#spin_analysis) use these columns.

### equal_area_rings

**In plain words:** It lists the rings of the equal-area pixel grid. For each ring it gives the cosine of the colatitude, the number of pixels and the first longitude. You need it to place the pixels.

**Sources:** `equal_area_rings`: method in docs/methods/spin.md#equal_area_rings; Gorski 2005 (constants; not read; locator missing); incomplete: Gorski et al. 2005 is named but not read.

**Inputs:** `n_side`: from 1 to 4096. `out`: an output slice with `3 * (4*n_side - 1)` items.

**Result:** Three values for each ring, from the north: the cosine of the colatitude of its pixel centres, the number of pixels, and the first longitude in radians.

**It fails when:** `n_side` is 0 or above 4096 (names `n_side`), or `out` has another length than `3 * (4*n_side - 1)` (a `Length` error). `out` stays unchanged after an error.

**Method:** Closed formulas for the polar caps and the equatorial belt.

**More detail:** The grid has `4*n_side - 1` rings and `12*n_side^2` pixels, and all pixels have the same area. This is the layout of [HEALPix](https://en.wikipedia.org/wiki/HEALPix) (Górski et al. 2005, as the code cites). The picture shows the case `n_side = 1`: three rings of 4 pixels with the cosines 2/3, 0 and -2/3. The doc test checks the first ring: 4 pixels and the cosine 2/3.

**How it fits:** [`equal_area_pixels`](#equal_area_pixels) gives the total count of pixels. The map of [`spin_synthesis`](#spin_synthesis) holds the pixels ring by ring in this order.

### equal_area_pixels

**In plain words:** It gives the number of pixels of the equal-area grid. You need it to make a map buffer of the right size.

**Sources:** `equal_area_pixels`: method in docs/methods/spin.md#equal_area_pixels; Gorski 2005 (see-also; not read; locator missing); complete.

**Inputs:** `n_side`: from 1 to 4096.

**Result:** `12 * n_side^2`.

**It fails when:** `n_side` is 0 or above 4096. The error names `n_side`.

**Method:** One multiplication.

**More detail:** The doc test checks that `n_side = 2` gives 48 pixels. All pixels have the same area, so each covers `4 pi / (12 n_side^2)` of the unit sphere.

**How it fits:** The map that [`spin_synthesis`](#spin_synthesis) writes and [`spin_analysis`](#spin_analysis) reads has this length. [`equal_area_rings`](#equal_area_rings) gives the layout.

### spin_coefficient_index

**In plain words:** It tells where the coefficient of one degree and order sits in the coefficient array of a spin field. You need it to read or write one coefficient.

**Sources:** `spin_coefficient_index`: method in docs/methods/spin.md#spin_coefficient_index; complete.

**Inputs:** `top`: the top degree, at most 4096. `l`: the degree, at most `top`. `m`: the order, from `-l` to `l`.

**Result:** The index in an array of `(top+1)^2` items. Orders run from `-top` to `top`, and the degrees rise inside each order.

**It fails when:** `top` is above 4096, `l` is above `top`, or `|m|` is above `l`. The error names `top`, `l` or `m`.

**Method:** A closed formula.

**More detail:** A complex field has coefficients for both signs of the order, so the array is larger than the one of [`coefficient_index`](#coefficient_index). The doc test checks that `spin_coefficient_index(1, 0, 0)` is 1.

**How it fits:** [`spin_synthesis`](#spin_synthesis) and [`spin_analysis`](#spin_analysis) use this layout. The real-map layout is [`coefficient_index`](#coefficient_index).

### spin_scratch_len

**In plain words:** It tells how many work slots the spin transforms need. Call it before you make the scratch buffer.

**Sources:** `spin_scratch_len`: method in docs/methods/spin.md#spin_scratch_len; complete.

**Inputs:** `top`: the top degree.

**Result:** `5 * top + 3`.

**It fails when:** It never fails. The transforms check `top`.

**Method:** One formula.

**More detail:** Every spin transform needs a scratch slice with at least this many items. The function is a `const fn`, so you can use it to size an array at compile time.

**How it fits:** It is the spin counterpart of [`scratch_len`](#scratch_len). Use it with [`spin_synthesis`](#spin_synthesis) and [`spin_analysis`](#spin_analysis).

### spin_synthesis

**In plain words:** It builds a map of a field with spin on the equal-area grid from its coefficients. You need it to see the field that your coefficients describe.

**Sources:** `spin_synthesis`: method in docs/methods/spin.md#spin_synthesis; incomplete: sum over the harmonics; no source is named; the grid is from a paper that was not read.

**Inputs:** `spin`: from -2 to 2. `coefficients`: `(top+1)^2` finite complex numbers. `top`: the top degree, at most 4096. `n_side`: from 1 to 4096. `map`: an output slice of `12*n_side^2` complex items. `scratch`: at least `5*top+3` items.

**Result:** The complex map, ring by ring from the north, each ring from its first longitude eastward.

**It fails when:** `spin`, `n_side`, `top` or a coefficient value is invalid (`InvalidInput`). `coefficients`, `map` or `scratch` has a wrong length (a `Length` error). `map` stays unchanged after an error.

**Method:** A direct sum over degrees and orders for each pixel, with the scaled recurrence of [`spin_column`](#spin_column).

**More detail:** Each pixel value is the sum over `l` and `m` of the coefficient times the spin-weighted function. Coefficients of a degree below `|spin|` are not used. The cost is O(pixels * top). The doc test uses spin 0 with one coefficient and gets the map value 1 at the first pixel.

**How it fits:** It is the inverse of [`spin_analysis`](#spin_analysis). [`spin_synthesis_u`](#spin_synthesis_u) adds uncertainty. [`equal_area_pixels`](#equal_area_pixels) gives the map length.

### spin_analysis

**In plain words:** It finds the coefficients of a field with spin that you measured on the equal-area grid. You need it to see which patterns the field holds.

**Sources:** `spin_analysis`: method in docs/methods/spin.md#spin_analysis; incomplete: equal-weight sum; no source is named in the code.

**Inputs:** `spin`: from -2 to 2. `map`: `12*n_side^2` complex values. `n_side`: from 1 to 4096. `top`: the top degree, at most 4096. `coefficients`: an output slice with `(top+1)^2` items. `scratch`: at least `5*top+3` items.

**Result:** The complex coefficients. Coefficients of a degree below `|spin|` are set to zero.

**It fails when:** The errors of [`spin_synthesis`](#spin_synthesis), and `map` has a value that is not finite. `coefficients` stays unchanged after an error.

**Method:** A sum over the pixels with equal weights `4 pi / (12 n_side^2)`.

**More detail:** Equal weights are not an exact [quadrature](https://en.wikipedia.org/wiki/Quadrature_(mathematics)), so a band-limited map gives an error. With `n_side = 8`, top degree 15 and random coefficients, the largest error relative to the largest coefficient was 0.033 for spin 0 and 0.031 for spin 2. [`spin_analysis_refined`](#spin_analysis_refined) lowers that error. The cost is O(pixels * top).

**How it fits:** It is the inverse of [`spin_synthesis`](#spin_synthesis), with the error above. For a lower error use [`spin_analysis_refined`](#spin_analysis_refined). [`spin_analysis_u`](#spin_analysis_u) adds uncertainty.

### spin_analysis_refined

**In plain words:** It finds the coefficients like `spin_analysis` and then repeats the analysis on the part that is left over, to make the error smaller. You need it when the plain analysis is not accurate enough.

**Sources:** `spin_analysis_refined`: method in docs/methods/spin.md#spin_analysis_refined; incomplete: iteration on `spin_analysis`; no source is named in the code.

**Inputs:** The inputs of [`spin_analysis`](#spin_analysis) and `iterations`: the number of repeats. `buffers`: a `RefineBuffers` value with `residual` (the length of the map), `delta` (the length of the coefficients) and `scratch` (`5*top+3` items).

**Result:** The coefficients after the repeats.

**It fails when:** The errors of [`spin_analysis`](#spin_analysis), or `residual` or `delta` has a wrong length (a `Length` error).

**Method:** Start with [`spin_analysis`](#spin_analysis). Then `iterations` times, subtract the synthesis of the coefficients from the map, analyze the remainder and add it.

**More detail:** This is an iterative correction. With three repeats and the test case of [`spin_analysis`](#spin_analysis), the largest relative error fell to 7e-5 for spin 0 and 5e-5 for spin 2. Each repeat costs one synthesis and one analysis, so the cost is O(pixels * top) per repeat.

**How it fits:** It calls [`spin_analysis`](#spin_analysis) and [`spin_synthesis`](#spin_synthesis). Use it in place of the plain analysis when you can afford the repeats.

### spin_synthesis_u

**In plain words:** It builds the spin map like `spin_synthesis` and also gives the variance of each pixel. You need it when your coefficients have errors.

**Sources:** `spin_synthesis_u`: same method as `spin_synthesis`; incomplete: same method as `spin_synthesis`, which is open.

**Inputs:** The inputs of [`spin_synthesis`](#spin_synthesis), and `std_dev`: one non-negative value, or `2 * (top+1)^2` values (real and imaginary for each coefficient in turn). `variance`: an output slice of `ComplexVariance` with the length of the map.

**Result:** The map with the same bits as [`spin_synthesis`](#spin_synthesis), and for each pixel the variance of the real part, of the imaginary part and their covariance.

**It fails when:** [`spin_synthesis`](#spin_synthesis) fails, or `std_dev` has a negative or non-finite value or a wrong length, or `variance` has a wrong length. Outputs stay unchanged after an error.

**Method:** Exact variance of a linear map. The sums run over the degrees first, then over the orders with the squared phase.

**More detail:** The errors of the parts are independent. The map is linear in the coefficients, so for a pixel the variances are sums of the squares of the real and imaginary parts of each term. The doc test checks that zero deviations give zero variance and that a negative deviation is an error.

**How it fits:** It is the uncertainty form of [`spin_synthesis`](#spin_synthesis). The other direction is [`spin_analysis_u`](#spin_analysis_u).

### spin_analysis_u

**In plain words:** It finds the spin coefficients like `spin_analysis` and also gives the variance of each one. You need it when the pixels of your map have errors.

**Sources:** `spin_analysis_u`: same method as `spin_analysis`; incomplete: same method as `spin_analysis`, which is open.

**Inputs:** The inputs of [`spin_analysis`](#spin_analysis), and `std_dev`: one non-negative value, or `2 * 12 * n_side^2` values (real and imaginary for each pixel in turn). `variance`: an output slice of `ComplexVariance` with the length of the coefficients.

**Result:** The coefficients with the same bits as [`spin_analysis`](#spin_analysis), and for each one the variance of the real part, of the imaginary part and their covariance.

**It fails when:** [`spin_analysis`](#spin_analysis) fails, or `std_dev` has a negative or non-finite value or a wrong length, or `variance` has a wrong length. Outputs stay unchanged after an error.

**Method:** Exact variance of a linear map. For each ring and order the sums over the pixels of the squared phase are done once, then weighted by the square of the function at the ring.

**More detail:** The errors of the pixels are independent. Because the analysis is linear in the map, the variances are exact. The variance is that of the plain analysis. It does not include the error of the equal-weight sum that [`spin_analysis`](#spin_analysis) describes, because that error is a bias of the method, not noise in the data.

**How it fits:** It is the uncertainty form of [`spin_analysis`](#spin_analysis). The other direction is [`spin_synthesis_u`](#spin_synthesis_u).

## Vector fields, gradient and Laplacian


These functions work on a sphere of radius `radius` (a length; any unit, the same as the field's length unit). A tangent field has a north and an east component. The gradient part `S` and the curl part `T` are scalar potentials: `v = grad S + r x grad T`. Degree 0 has no vector part and is written as zero. Method: Laplace-Beltrami calculus on the sphere, derived from the definition (`read: none`, `locator: missing`). Buffers: `VectorBuffers { work: vector_work_len(top, n_side) complex items, scratch: spin_scratch_len(top) items }`.

### vector_work_len

**In plain words:** It gives the size of the complex work buffer for the vector functions.

**Sources:** `vector_work_len`: method in docs/methods/vector.md#vector_work_len; complete.

**Inputs:** `top`, `n_side`.

**Result:** `2 * (12 n_side^2 + (top+1)^2)`.

**It fails when:** never.

**Example:** `assert_eq!(ricemath_sht::vector_work_len(1, 1), 32);`

### vector_synthesis

**In plain words:** It builds the north and east maps of a tangent field from gradient and curl coefficients.

**Sources:** `vector_synthesis`: method in docs/methods/vector.md#vector_synthesis; incomplete: calculus of the sphere stated in the module doc; no source was read and the identities are not derived.

**Inputs:** `gradient`, `curl`: coefficients of `S` and `T` ((top+1)(top+2)/2 items); `top` (at most 4096); `radius` (finite, above 0); `n_side` (1 to 4096); `north`, `east`: maps of `12 n_side^2` items; `buffers`.

**Result:** The maps, in the unit of the field. Sign: spin-1 field `v_n - i v_e` has coefficients `sqrt(l(l+1)) (S + iT) / R`.

**It fails when:** an argument is outside its limit or a buffer has the wrong length (`InvalidInput` or `Length`).

**Example:** `vector_synthesis(&g, &c, top, 1.0, n_side, &mut north, &mut east, VectorBuffers { work: &mut work, scratch: &mut scratch })?;` (see `tests/vector.rs`).

### gradient_field

**In plain words:** Same as `vector_synthesis` with no curl part: the gradient of a scalar field `S`, in units of `S` per length.

**Sources:** `gradient_field`: same method as `vector_synthesis`; incomplete: same method as `vector_synthesis`, which is open.

**Inputs:** `coefficients`, `top`, `radius`, `n_side`, `north`, `east`, `buffers`.

**It fails when:** as `vector_synthesis`.

**Example:** `gradient_field(&s, top, 6.371e6, n_side, &mut north, &mut east, buffers)?;`

### vector_analysis

**In plain words:** It finds the gradient and curl coefficients of a wind field. It reverses `vector_synthesis` (tested to 1e-4 of the largest value after refinement).

**Sources:** `vector_analysis`: method in docs/methods/vector.md#vector_analysis; incomplete: calculus of the sphere stated in the module doc; no source was read and the identities are not derived.

**Inputs:** `wind: Wind { north, east }`, `n_side`, `top`, `radius`, `iterations` (refinement passes), `gradient`, `curl` (outputs), `buffers`.

**It fails when:** an argument is outside its limit or a buffer has the wrong length.

**Example:** `vector_analysis(Wind { north: &n, east: &e }, n_side, top, 1.0, 3, &mut g, &mut c, buffers)?;`

### divergence

**In plain words:** It gives the coefficients of the divergence of a wind field, in field unit per length. It is the Laplacian of the gradient part.

**Sources:** `divergence`: method in docs/methods/vector.md#divergence; incomplete: identities stated in the module doc; no source was read and they are not derived.

**Inputs:** as `vector_analysis` with one output `out`.

**It fails when:** as `vector_analysis`.

**Example:** `divergence(Wind { north: &n, east: &e }, n_side, top, 1.0, 3, &mut out, buffers)?;`

### vertical_curl

**In plain words:** It gives the coefficients of the vertical curl of a wind field. Solid-body rotation `omega` has curl `2 omega cos(theta)`.

**Sources:** `vertical_curl`: method in docs/methods/vector.md#vertical_curl; incomplete: identities stated in the module doc; no source was read and they are not derived.

**Inputs:** as `divergence`.

**It fails when:** as `divergence`.

**Example:** `vertical_curl(Wind { north: &n, east: &e }, n_side, top, 1.0, 3, &mut out, buffers)?;`

### laplacian

**In plain words:** It multiplies each coefficient of degree `l` by `-l(l+1)/R^2`, in place.

**Sources:** `laplacian`: method in docs/methods/vector.md#laplacian; complete.

**Inputs:** `coefficients`, `top`, `radius` (finite, above 0).

**It fails when:** `top` is above 4096, `radius` is not finite or not above 0, or the slice has the wrong length.

**Example:** `laplacian(&mut coefficients, top, 2.0)?;`

### inverse_laplacian

**In plain words:** It divides by `-l(l+1)/R^2`. Degree 0 has no inverse and is set to zero (the mean is lost).

**Sources:** `inverse_laplacian`: method in docs/methods/vector.md#inverse_laplacian; complete.

**Inputs, errors:** as `laplacian`.

**Example:** `inverse_laplacian(&mut coefficients, top, 2.0)?;`

### gaussian_smooth

**In plain words:** It multiplies degree `l` by `exp(-l(l+1) sigma^2 / (2 R^2))`, a Gaussian of width `sigma` (a length) on the sphere.

**Sources:** `gaussian_smooth`: method in docs/methods/vector.md#gaussian_smooth; complete.

**Inputs:** `coefficients`, `top`, `radius`, `sigma` (finite, 0 or more).

**It fails when:** as `laplacian`, or `sigma` is negative or not finite.

**Example:** `gaussian_smooth(&mut coefficients, top, 1.0, 0.1)?;`

### laplacian_u, inverse_laplacian_u, gaussian_smooth_u

**In plain words:** The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`.

**Sources:** `laplacian_u`: same method as `laplacian`; complete. `inverse_laplacian_u`: same method as `inverse_laplacian`; complete. `gaussian_smooth_u`: same method as `gaussian_smooth`; complete.

**Example:** `laplacian_u(&mut c, &sd, top, 1.0, &mut var)?;`

**Left out:** `_u` forms of `vector_synthesis`, `gradient_field`, `vector_analysis`, `divergence` and `vertical_curl`: they need the covariance of the spin transform, which the crate does not propagate for the refinement loop.

## Wigner 3j symbols, Clebsch-Gordan and Gaunt coefficients


All five functions take integer degrees and orders (no unit). Degrees are `usize`, orders are `isize`. A forbidden combination gives 0. An order larger than its degree is an error.

### wigner_3j

**In plain words:** It gives the Wigner 3j symbol `(j1 j2 j3; m1 m2 m3)`. This number says how three angular momenta couple to zero total.

**Sources:** `wigner_3j`: method in docs/methods/wigner3j.md#wigner_3j; incomplete: recurrence derived in no document; the module doc says no paper was read.

**Inputs:** `j1`, `j2` at most 1023, `j3` at most 2046, and the orders `m1`, `m2`, `m3` with `|m| <= j` for each column.

**Result:** The symbol in `f32` or `f64`. It is 0 when `m1 + m2 + m3` is not 0 or `j3` is outside `|j1 - j2| ..= j1 + j2`.

**It fails when:** a degree is above its limit or an order is larger than its degree. The error names `j1`, `j2`, `j3`, `m1`, `m2` or `m3`.

**Method:** The three-term recurrence in `j3`, up from the smallest and down from the largest third degree, joined in the middle, scaled, and normalised by the sum rule.

**More detail:** The tests agree with high-precision values to 1e-14 in `f64` up to degree 1000. The function needs about 16 kB of stack.

**Example:** `let v: f64 = wigner_3j(1, 1, 0, 0, 0, 0)?;` gives `-1/sqrt(3)`.

### wigner_3j_range

**In plain words:** It gives the smallest third degree and the number of third degrees of one family. Use the count as the length of `out` for `wigner_3j_all`.

**Sources:** `wigner_3j_range`: method in docs/methods/wigner3j.md#wigner_3j_range; complete.

**Inputs:** `j1`, `j2` (at most 1023), `m1`, `m2` (`|m| <= j`).

**Result:** `(j3_min, count)`.

**It fails when:** a degree is above 1023 or an order is larger than its degree.

**Example:** `let (jmin, count) = wigner_3j_range(2, 3, 1, -1)?;` gives `(1, 5)`.

### wigner_3j_all

**In plain words:** It fills the symbols of all allowed third degrees in one call. It is the fast way to get many values.

**Sources:** `wigner_3j_all`: same method as `wigner_3j`; incomplete: same method as `wigner_3j`, which is open.

**Inputs:** `j1`, `j2`, `m1`, `m2` as above. `out`: a slice with exactly `count` items.

**Result:** `out[i]` is `(j1 j2 j3; m1 m2 -m1-m2)` for `j3 = j3_min + i`. The call returns `j3_min`.

**It fails when:** an argument is invalid, or `out` has another length than `count` (the error names `out`). `out` stays unchanged after a check error.

**Method:** As `wigner_3j`. With `m1 = m2 = 0` the symbols with odd `j1 + j2 + j3` are exact zeros.

**Example:** `let mut out = [0.0_f64; 3]; let first = wigner_3j_all(1, 1, 0, 0, &mut out)?;` gives `first = 0` and the values of `(1 1 j3; 0 0 0)` for `j3 = 0, 1, 2`.

### clebsch_gordan

**In plain words:** It gives the Clebsch-Gordan coefficient `<j1 m1 j2 m2 | j m>`: the share of the coupled state `|j m>` in the product state `|j1 m1>|j2 m2>`.

**Sources:** `clebsch_gordan`: method in docs/methods/wigner3j.md#clebsch_gordan; incomplete: textbook relation to the 3j symbol; no source was read.

**Inputs:** `j1`, `j2` at most 1023, `j` at most 2046, and orders with `|m| <= j` for each state.

**Result:** `(-1)^(j1 - j2 + m) sqrt(2j + 1) (j1 j2 j; m1 m2 -m)`, with the sign rule of Condon and Shortley. It is 0 when `m1 + m2 != m` or the triangle rule fails.

**It fails when:** a degree is above its limit or an order is larger than its degree. The error names `j1`, `j2`, `j`, `m1`, `m2` or `m`.

**Example:** `let v: f64 = clebsch_gordan(1, 0, 1, 0, 0, 0)?;` gives `-1/sqrt(3)`.

### gaunt

**In plain words:** It gives the integral over the sphere of three spherical harmonics. You need it for the product of two patterns.

**Sources:** `gaunt`: method in docs/methods/wigner3j.md#gaunt; incomplete: textbook relation to the 3j symbol; no source was read.

**Inputs:** `l1`, `l2` at most 1023, `l3` at most 2046, orders with `|m| <= l`.

**Result:** The integral of `Y(l1,m1) Y(l2,m2) Y(l3,m3)`, with no conjugate. It is 0 when the orders do not sum to 0, the triangle rule fails or `l1 + l2 + l3` is odd.

**It fails when:** a degree is above its limit or an order is larger than its degree. The error names `l1`, `l2`, `l3`, `m1`, `m2` or `m3`.

**Example:** `let g: f64 = gaunt(0, 0, 0, 0, 0, 0)?;` gives `1/sqrt(4 pi)`.

**Left out:** `_u` forms: all inputs are integers, so there is no input uncertainty to carry.

## Power spectrum of a masked field


A mask is a map of weights that is 0 where there is no data. The spectrum of the masked field mixes degrees. These functions build the mixing matrix of a mask, bin it and undo it. They cover scalar fields only. The mask spectrum `W(l)` is `(|a_l0|^2 + 2 sum_(m>0) |a_lm|^2) / (2 l + 1)` for the orthonormal coefficients of the mask, the same as [`power_spectrum`](#power_spectrum). A mask equal to 1 has `W(0) = 4 pi`. The expected spectrum of the masked field is `sum over l2 of M(l1, l2) C(l2)` with `M(l1, l2) = (2 l2 + 1) / (4 pi) sum over l3 of (2 l3 + 1) W(l3) (l1 l2 l3; 0 0 0)^2`.

### mask_coupling

**In plain words:** It builds the matrix that tells how much power of degree `l2` leaks into degree `l1` because of the mask.

**Sources:** `mask_coupling`: method in docs/methods/masked.md#mask_coupling; incomplete: formula stated in the module doc; the full derivation and a read source are missing.

**Inputs:** `w`: the mask spectrum `W(l)`, finite, not negative, at least one value; give it up to degree `2 * top` (missing degrees count as 0). `top`: the largest degree, at most 1023. `out`: `(top + 1)^2` values.

**Result:** `out[l1 * (top + 1) + l2]` is `M(l1, l2)`, without a unit. A mask equal to 1 gives the unit matrix.

**It fails when:** `top` is above 1023, `w` is empty or has a value that is not finite or is negative (the error names `w`), or `out` has the wrong length. `out` stays unchanged after an error.

**Method:** A sum over the third degree of the family of [`wigner_3j_all`](#wigner_3j_all). It is derived from the product of two harmonics and was checked against direct quadrature of the triple Legendre integral.

**Example:** `mask_coupling(&[4.0 * PI, 0.0, 0.0], 1, &mut m)?;` gives the unit matrix `[1, 0, 0, 1]`.

### bin_matrix

**In plain words:** It merges the matrix into bands of degrees, so the problem is small and can be solved.

**Sources:** `bin_matrix`: method in docs/methods/masked.md#bin_matrix; complete.

**Inputs:** `m`: the matrix of `mask_coupling`. `top`. `edges`: rising bin edges; bin `b` holds the degrees `edges[b] .. edges[b + 1]`, and the last edge is at most `top + 1`. `out`: `(edges.len() - 1)^2` values.

**Result:** `K(b, c)`, the mean over the degrees of bin `b` of the sum of `M(l1, l2)` over the degrees of bin `c`. The true spectrum is taken as constant inside a bin.

**It fails when:** `top` is above 1023, `edges` has fewer than 2 items, does not rise strictly or ends above `top + 1`, or a slice has the wrong length (the error names `m` or `out`).

**Example:** `bin_matrix(&[1.0, 0.0, 0.0, 1.0], 1, &[0, 2], &mut k)?;` gives `k = [1.0]`.

### bin_spectrum

**In plain words:** It averages a spectrum over the same bands.

**Sources:** `bin_spectrum`: method in docs/methods/masked.md#bin_spectrum; complete.

**Inputs:** `c`: a spectrum. `edges` as above, with a last edge at most `c.len()`. `out`: one value for each bin.

**Result:** the mean of `c[l]` in each bin, in the unit of `c`.

**It fails when:** `edges` is invalid (the error names `edges`) or `out` has the wrong length.

**Example:** `bin_spectrum(&[1.0, 3.0, 5.0, 7.0], &[0, 2, 4], &mut out)?;` gives `[2.0, 6.0]`.

### bin_spectrum_u

**In plain words:** It bins measured spectrum values and carries their independent errors into each mean.

**Sources:** `bin_spectrum_u`: method in docs/methods/uncertain-rest-2.md#bin_spectrum_u; complete.

**Inputs:** A slice of `Measured<f64>` values, integer bin edges and an output slice of `Uncertain<f64>`.

**Result:** Each value equals `bin_spectrum` bit for bit. Each standard deviation is `sqrt(sum(s_i^2)) / n`. Values and deviations have the spectrum unit. Bins do not overlap.

**It fails when:** Edges are invalid, values are not finite or the output length is wrong. The output stays unchanged on an error. The measured type rejects invalid deviations.

**Precision:** The value uses the plain sum order. Deviations are scaled by their largest value before `hypot` to avoid intermediate overflow and underflow. The linear variance rule is exact.

**Example:** Values `[1, 3]` with deviations `[3, 4]` and edges `[0, 2]` give value `2` and deviation `2.5`.

### decouple

**In plain words:** It solves for the binned spectrum of the sky from the binned spectrum of the masked field.

**Sources:** `decouple`: method in docs/methods/masked.md#decouple; incomplete: Gauss-Jordan solve; no source is named in the code.

**Inputs:** `k`: the binned matrix (`n` by `n`). `n`. `c`: the binned spectrum of the masked field (`n` values). `work`: `decouple_work_len(n)` values of `f64`. `out`: `n` values.

**Result:** `x` with `K x = c`, in the unit of `c`. The solve uses `f64`.

**It fails when:** `n` is 0, `k` is not finite, a slice has the wrong length, or the matrix cannot be solved (its condition number is above about 6.7e7). In the last case the error names `k` and asks for wider bins.

**Method:** Gauss-Jordan elimination with partial pivoting.

**Example:** `decouple(&[2.0, 0.0, 0.0, 4.0], 2, &[2.0, 2.0], &mut work, &mut x)?;` gives `x = [1.0, 0.5]`.

### decouple_u

**In plain words:** It does the same as `decouple` and also gives the uncertainty of each result.

**Sources:** `decouple_u`: same method as `decouple`; incomplete: same method as `decouple`, which is open.

**Inputs:** As `decouple`, plus `std_dev`: one standard uncertainty for each `c` value (finite, not negative, independent), and `uncertainty`: `n` values.

**Result:** The values of `decouple` (same bits) and `u(x_i)^2 = sum over j of (K^-1)_ij^2 u(c_j)^2`. The rule is exact for this linear solve. `K` is taken as exact, and cosmic variance is not included.

**It fails when:** as `decouple`, or `std_dev` has a value that is negative or not finite.

**Example:** `decouple_u(&[2.0], 1, &[4.0], &[1.0], &mut work, &mut x, &mut u)?;` gives `x = 2.0` and `u = 0.5`.

### apodised_cap

**In plain words:** It gives the value of a smooth round mask at one colatitude.

**Sources:** `apodised_cap`: method in docs/methods/masked.md#apodised_cap; complete.

**Inputs:** `theta` in `[0, pi]`, `radius` in `(0, pi]`, `width` in `[0, radius]`, all in radians. The cap is centred on the pole.

**Result:** 1 for `theta <= radius - width`, 0 for `theta >= radius`, and `(1 + cos(pi (theta - radius + width) / width)) / 2` between. No unit.

**It fails when:** an argument is out of range; the error names it.

**Example:** `apodised_cap(0.75, 1.0, 0.5)?` gives `0.5`.

### apodised_cap_spectrum

**In plain words:** It gives `W(l)` of that cap, ready for `mask_coupling`.

**Sources:** `apodised_cap_spectrum`: method in docs/methods/masked.md#apodised_cap_spectrum; incomplete: quadrature on the two pieces of the mask; no source is named in the code.

**Inputs:** `radius`, `width` as above. `top`: at most 2046 (use `2 * top` of the data). `work`: `apodised_cap_work_len(top)` values of `f64`. `out`: `top + 1` values.

**Result:** `W(l)` for `l = 0 ..= top`, from Gauss-Legendre quadrature in `theta` on the two smooth pieces of the mask (`2 top + 32` nodes each).

**It fails when:** `top`, `radius` or `width` is out of range, or `work` or `out` has the wrong length. `out` stays unchanged after an error.

**Example:** `apodised_cap_spectrum(PI, 0.0, 2, &mut work, &mut w)?;` (the whole sphere) gives `w[0] = 4 pi` and `w[1] = w[2] = 0`.

**Uncertainty:** `apodised_cap_u` carries errors in the cap angles. Coupling matrices and the cap spectral state need correlations between elements. Separate standard deviations would lose those correlations. Use caller Monte Carlo for these outputs. `decouple_u` carries independent spectrum errors through an exact matrix solve.

## Amplitude and phase

### polar

**In plain words:** It turns a complex number and its uncertainty into a size and an angle, each with its own uncertainty. You need it when you want the amplitude and the phase of one coefficient.

**Sources:** `polar`: method in docs/methods/uncertainty.md#polar; complete.

**Inputs:** `value`: a finite `Complex`. `variance`: a `ComplexVariance` with finite values and non-negative variances.

**Result:** A `Polar` value: the amplitude, its standard uncertainty, the phase in radians from `-pi` to `pi`, and its standard uncertainty in radians.

**It fails when:** `value` or `variance` is not finite, a variance is negative, or `value` is zero within its uncertainty. In the last case the squared amplitude is not above the largest variance in any direction, so the phase has no meaning. All give an `InvalidInput` error.

**Method:** First-derivative (linear) propagation of the variances into the amplitude and the phase.

**More detail:** The uncertainty along the direction of the value gives the amplitude error. The uncertainty across that direction, divided by the amplitude, gives the phase error. The doc test uses the value `3 + 4i` with variance 0.01 in both parts and gets the amplitude 5 with the uncertainty 0.1. The test also checks that the value `0.01` with the same variance gives an error.

**How it fits:** Use it on a coefficient and its variance from [`analysis_u`](#analysis_u), [`rotate_u`](#rotate_u) or [`spin_analysis_u`](#spin_analysis_u).


## Fortran

The Fortran module `ricemath_sht` (folder `fortran/`) has one subroutine for each function above, named `sht_<name>`, with a `_f32` form for single precision. The page [fortran/README.md](../../fortran/README.md) lists each subroutine with its inputs, units, errors and result.

- Errors are a `status` argument. `SHT_OK` is 0. A bad input gives a code and never stops the program.
- Angles are in radians. `std_dev` arguments have the unit of the values they belong to.
- Fortran has optional arguments, so the `_u` functions are the same subroutine with `std_dev` and an uncertainty output.
- The work buffers (`scratch_len`) are allocated inside the subroutine. The scratch routines only tell the size.
- Not offered in Fortran: the vector functions (gradient, divergence, curl, Laplacian, smoothing) and the Wigner 3j, Clebsch-Gordan and Gaunt functions. The C header does not have them.

Example, with its real output:

```fortran
call sht_gauss_legendre_rings(cosines, weights, status)   ! three rings
print "(2f20.16)", cosines(1), weights(1)
```

```
  0.7745966692414834  0.5555555555555552
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
