# ricemath-sht for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

This package calls the ricemath-sht C library from PHP 8.2 or later.
It turns a map on a sphere into coefficients, and it turns coefficients back into a map.
It rotates coefficients, gives the power at each degree, and carries a standard deviation through each uncertain call.
The namespace is `RiceMath\Sht`.
The code uses the FFI extension. It has no other package.

## Install

Copy the `php/` folder into your project.
Build the C library from this repository:

```sh
cargo build --release --offline --locked -p ricemath-sht-capi
```

Use a Composer path repository. Point it at the copied `php/` folder.
The package name in that folder is `ricemath/sht`.
Add the path repository and the package name in your `composer.json`.
Do not run a `composer require ricemath/` command.

```json
{
    "repositories": [
        {"type": "path", "url": "php"}
    ],
    "require": {
        "ricemath/sht": "@dev"
    }
}
```

Set `RICEMATH_SHT_LIB` to the built library file, or copy that file into `php/lib/`.
The loader tries three places, in this order:

1. The file named by `RICEMATH_SHT_LIB`.
2. `libricemath_sht_capi.so`, `libricemath_sht_capi.dylib` or `ricemath_sht_capi.dll` in `php/lib/`.
3. The same file names on the system search path.

When none of them loads, the error names each path that was tried.

## FFI on a command and on a web server

The calls need the FFI extension.
On a command, run PHP with `ffi.enable=1`.
A web server does not enable FFI for a request.
Keep `ffi.enable=preload`.
Put a preload script in `opcache.preload`.
That script loads this package with `RiceMath\Sht\Library::ffi()` while the server starts.
A request then uses the preloaded library.
Do not set `ffi.enable=true` for a public web server.

## Example

```php
<?php
declare(strict_types=1);
error_reporting(E_ALL);
$here = __DIR__;
$autoload = '';
for ($i = 0; $i < 8; $i++) {
    if (is_file($here . '/php/src/autoload.php')) {
        $autoload = $here . '/php/src/autoload.php';
        break;
    }
    if (is_file($here . '/src/autoload.php')) {
        $autoload = $here . '/src/autoload.php';
        break;
    }
    $parent = dirname($here);
    if ($parent === $here) {
        break;
    }
    $here = $parent;
}
if ($autoload === '') {
    fwrite(STDERR, "Cannot find php/src/autoload.php\n");
    exit(1);
}
require $autoload;
use RiceMath\Sht\Sht;
echo 'index=' . Sht::coefficientIndex(2, 2, 1) . "\n";
$power = Sht::powerSpectrum([1.0625, 0.0], 0);
echo 'power=' . $power[0] . "\n";
```

Output:

```text
index=4
power=1.12890625
```

## Errors

A rejected input throws `ShtException`.
`kind` is an `ErrorKind`: `Invalid`, `Length`, `Overflow`, `NullBuffer` or `Internal`.
`argument` is the name from the C library.
`reason` is the text from the C library.
The process continues after the error.

```php
<?php
declare(strict_types=1);
use RiceMath\Sht\Grid;
use RiceMath\Sht\Sht;
use RiceMath\Sht\ShtException;
try {
    Sht::synthesis([0.0, 0.0], 1, new Grid(0, 2, 5));
} catch (ShtException $error) {
    echo $error->kind->name . ' ' . $error->argument . ' ' . $error->reason . "\n";
}
```

Output:

```text
Length coefficients wrong buffer length
```

## A result with a standard deviation

`Sht::polar` turns a complex value and its variance into an amplitude and a phase.
Each of those has a standard deviation.
Read `amplitude` with `amplitudeStdDev`, and read `phase` with `phaseStdDev`.
The standard deviation of the amplitude uses the unit of the value.
The standard deviation of the phase is in radians.
When the value is zero within its standard deviation, the phase has no meaning and the call fails.

```php
<?php
declare(strict_types=1);
use RiceMath\Sht\Sht;
$polar = Sht::polar(3.0, 4.0, [0.01, 0.01, 0.0]);
echo $polar->amplitude . "\n";
echo $polar->amplitudeStdDev . "\n";
```

Output:

```text
5
0.1
```

## Functions

`Native` has one static method for each C function.
Pass an array.
A number field is a key.
An input buffer is a list of numbers. Complex values are real, then imaginary.
An output buffer is the number of elements.
A grid is `kind`, `count` and `longitudes`.
The method returns the output lists.
`Sht` wraps the calls in the example.
The float form shares the line of the function.
The uncertain form has its own line.
A bulk call and a batch call each have a line.

<!-- functions:begin -->
| Function | What it does | Inputs | Result |
| --- | --- | --- | --- |
| `gauss_legendre_rings(cosines, weights)` | It gives the rings of a grid that is best for adding up a function on a sphere. For each ring it gives the cosine of the colatitude and a weight. You need it when you want the grid of a Gauss–Legendre transform. The float form shares this line and uses float values. | `cosines`: an output slice with one item for each ring, 1 to 65535 items. `weights`: an output slice with the same length. Both can be `f32` or `f64`. | The cosines of the colatitudes, from the north pole to the south pole, and the weight of each ring. The weights add up to 2. |
| `legendre_column(m, cosine)` | It gives the latitude part of the wave patterns of one order, for many degrees at once. You need it to build your own transform or to check a pattern. The float form shares this line and uses float values. | `m`: the order, at most 16384. `cosine`: the cosine of the colatitude, finite and in [-1, 1]. `out`: an output slice, not empty. It must not reach a degree above 16384. | `out[i]` is the value for degree `m + i`, with unit norm and the Condon–Shortley sign. |
| `legendre_value(m, degree, x)` | It gives one value of the latitude part of one wave pattern. You need it when you want one degree, not a whole column. The float form shares this line and uses float values. | `m`: the order, at most 16384. `degree`: from `m` to 16384. `x`: the cosine of the colatitude, finite and in [-1, 1]. | The orthonormal associated Legendre function of order `m` and degree `degree` at `x`. |
| `ring_weights(rings)` | It gives the rings and the weights for any of the four grid families. You need it when you want to see or reuse the rings that a transform uses. The float form shares this line and uses float values. | `rings`: a `Rings` value with the ring count, 1 to 65535 (at least 2 for Clenshaw–Curtis). `cosines` and `weights`: output slices, each with exactly that many items. | The cosines of the colatitudes, from north to south, and the weights. The weights add up to 2. |
| `coefficient_index(top, l, m)` | It tells where the coefficient of one degree and one order sits in the coefficient array. You need it to read or write a single coefficient. The float form shares this line and uses float values. | `top`: the top degree, at most `MAX_DEGREE`. `l`: the degree, at most `top`. `m`: the order, at most `l`. | The index in the array. The array holds `(top+1)*(top+2)/2` items. Order zero comes first (degrees 0 to `top`), then order 1, and so on. |
| `synthesis_at(coefficients, top, longitude, cosine)` | It gives the value of the map at one point on the sphere, from the coefficients. You need it for a single location. For a whole grid use `synthesis`. The float form shares this line and uses float values. | `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree. `longitude`: finite, in radians. `cosine`: the cosine of the colatitude, finite and in [-1, 1]. | The real value `a_l0 Y_l0 + 2 Re(a_lm Y_lm)`, summed over all degrees and the positive orders. |
| `synthesis(coefficients, top, grid)` | It builds a map from coefficients on a ring grid. You need it to see the sky or the field that your coefficients describe. The float form shares this line and uses float values. The uncertain form `synthesis_u` has its own line. | `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree, at most `MAX_DEGREE`. `grid`: a `Grid`. `map`: an output slice with `rings * longitudes` items. `scratch`: at least [`scratch_len`](#scratch_len) items. | The real map, ring by ring from the north. Ring sample `j` has the longitude `2 pi j / longitudes`. |
| `analysis(map, grid, top)` | It finds the coefficients of a map that you measured on a ring grid. You need it to learn which wave patterns the map holds. The float form shares this line and uses float values. The uncertain form `analysis_u` has its own line. | `map`: `rings * longitudes` finite values, ring by ring from the north. `grid`: a `Grid`. `top`: the top degree, at most `MAX_DEGREE`. `coefficients`: an output slice with `(top+1)*(top+2)/2` items. `scratch`: at least [`scratch_len`](#scratch_len) items. | The complex coefficients for orders `m >= 0` in the order of [`coefficient_index`](#coefficient_index). |
| `synthesis_u(coefficients, std_dev, top, grid)` | It builds the map like `synthesis` and also gives the uncertainty of each map value. You need it when your coefficients have known errors. The float form shares this line and uses float values. | The inputs of [`synthesis`](#synthesis), and `std_dev`: one non-negative value for all parts, or `2 * (top+1)*(top+2)/2` values that give the real and the imaginary part of each coefficient in turn. `uncertainty`: an output slice with the length of the map. | The map, with the same bits as [`synthesis`](#synthesis), and the standard uncertainty of each map value. |
| `analysis_u(map, std_dev, grid, top)` | It finds the coefficients like `analysis` and also gives the uncertainty of each one. You need it when your map values have known errors. The float form shares this line and uses float values. | The inputs of [`analysis`](#analysis), and `std_dev`: one non-negative value for all samples, or one value for each map sample. `variance`: an output slice of `ComplexVariance` with `(top+1)*(top+2)/2` items. | The coefficients, with the same bits as [`analysis`](#analysis), and for each one the variance of the real part, the variance of the imaginary part and their covariance. |
| `wigner_d(l, beta)` | It gives the table of numbers that says how the patterns of one degree mix when you tilt the sphere. You need it to build a rotation of your own. The float form shares this line and uses float values. | `l`: the degree, at most 1024. `beta`: the tilt angle in radians, finite. `out`: an output slice with exactly `(2*l+1)^2` items. | The matrix `d^l_ab(beta)` in row order, with both orders `a` and `b` from `-l` to `l`. Each row has unit norm. |
| `rotate(top, alpha, beta, gamma)` | It turns a whole sky to a new orientation. You need it when you move from one coordinate frame to another, for example from the frame of the Earth to the frame of the sky. The float form shares this line and uses float values. The uncertain form `rotate_u` has its own line. | `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items, changed in place. `top`: the top degree, at most 1024. `alpha`, `beta`, `gamma`: the three angles in radians, each finite. `scratch`: at least `(2*top+1)^2 + 2*(top+1)` real items. | The coefficients of the rotated map, written over the input. |
| `rotate_u(std_dev, top, alpha, beta, gamma)` | It rotates like `rotate` and also gives the uncertainty of each rotated coefficient. You need it when your coefficients have errors. The float form shares this line and uses float values. | The inputs of [`rotate`](#rotate), and `std_dev`: one non-negative value, or interleaved real and imaginary values for all coefficients. `uncertainty`: an output slice of `ComplexVariance` with one item for each coefficient. | The rotated coefficients, with the same bits as [`rotate`](#rotate), and for each the variance of its real part, the variance of its imaginary part and the covariance. |
| `power_spectrum(coefficients, top)` | It finds how strong the map is at each size of pattern. You need it to summarize a map in one curve, as is common for the sky. The float form shares this line and uses float values. The uncertain form `power_spectrum_u` has its own line. | `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree. `out`: an output slice with `top+1` items. | `out[l]` is `C_l = (/a_l0/^2 + 2 sum over m>0 of /a_lm/^2) / (2*l+1)`, the mean squared coefficient of degree `l`. |
| `power_spectrum_u(coefficients, std_dev, top)` | It finds the power spectrum like `power_spectrum`, and also gives its uncertainty and the bias that noise adds. You need it when you measure a sky with noise. The float form shares this line and uses float values. | The inputs of [`power_spectrum`](#power_spectrum), and `std_dev`: one non-negative value, or interleaved real and imaginary values for all coefficients. `uncertainty` and `noise_bias`: output slices with `top+1` items each. | The power, its standard uncertainty by the first derivative, and the noise bias, for each degree. |
| `spin_column(spin, m, theta)` | It gives the spin-weighted patterns of one order for many degrees at once. You need it to build a transform of your own for fields with spin. The float form shares this line and uses float values. | `spin`: from -2 to 2. `m`: the order, with `/m/` at most 4096. `theta`: the colatitude in radians, finite. `out`: an output slice, not empty, that does not reach a degree above 4096. | `out[i]` is the value for the degree `max(/m/, /spin/) + i`, without the factor `e^(i m phi)`. |
| `spin_value(spin, m, degree, theta)` | It gives one value of the spin-weighted pattern of one degree and order. You need it to check one pattern of a field with spin. The float form shares this line and uses float values. | `spin`: from -2 to 2. `m`: the order, as an integer, with `/m/` at most 4096. `degree`: from `max(/m/, /spin/)` to 4096. `theta`: the colatitude in radians, finite. | The value without the factor `e^(i m phi)`. |
| `equal_area_rings(n_side)` | It lists the rings of the equal-area pixel grid. For each ring it gives the cosine of the colatitude, the number of pixels and the first longitude. You need it to place the pixels. The float form shares this line and uses float values. | `n_side`: from 1 to 4096. `out`: an output slice with `3 * (4*n_side - 1)` items. | Three values for each ring, from the north: the cosine of the colatitude of its pixel centres, the number of pixels, and the first longitude in radians. |
| `spin_scratch_len(top)` | It tells how many work slots the spin transforms need. Call it before you make the scratch buffer. The float form shares this line and uses float values. | `top`: the top degree. | `5 * top + 3`. |
| `equal_area_pixels(n_side)` | It gives the number of pixels of the equal-area grid. You need it to make a map buffer of the right size. The float form shares this line and uses float values. | `n_side`: from 1 to 4096. | `12 * n_side^2`. |
| `spin_coefficient_index(top, l, m)` | It tells where the coefficient of one degree and order sits in the coefficient array of a spin field. You need it to read or write one coefficient. The float form shares this line and uses float values. | `top`: the top degree, at most 4096. `l`: the degree, at most `top`. `m`: the order, from `-l` to `l`. | The index in an array of `(top+1)^2` items. Orders run from `-top` to `top`, and the degrees rise inside each order. |
| `spin_synthesis(spin, coefficients, top, n_side)` | It builds a map of a field with spin on the equal-area grid from its coefficients. You need it to see the field that your coefficients describe. The float form shares this line and uses float values. The uncertain form `spin_synthesis_u` has its own line. | `spin`: from -2 to 2. `coefficients`: `(top+1)^2` finite complex numbers. `top`: the top degree, at most 4096. `n_side`: from 1 to 4096. `map`: an output slice of `12*n_side^2` complex items. `scratch`: at least `5*top+3` items. | The complex map, ring by ring from the north, each ring from its first longitude eastward. |
| `spin_analysis(spin, map, n_side, top)` | It finds the coefficients of a field with spin that you measured on the equal-area grid. You need it to see which patterns the field holds. The float form shares this line and uses float values. The uncertain form `spin_analysis_u` has its own line. | `spin`: from -2 to 2. `map`: `12*n_side^2` complex values. `n_side`: from 1 to 4096. `top`: the top degree, at most 4096. `coefficients`: an output slice with `(top+1)^2` items. `scratch`: at least `5*top+3` items. | The complex coefficients. Coefficients of a degree below `/spin/` are set to zero. |
| `spin_analysis_refined(spin, map, n_side, top, iterations)` | It finds the coefficients like `spin_analysis` and then repeats the analysis on the part that is left over, to make the error smaller. You need it when the plain analysis is not accurate enough. The float form shares this line and uses float values. | The inputs of [`spin_analysis`](#spin_analysis) and `iterations`: the number of repeats. `buffers`: a `RefineBuffers` value with `residual` (the length of the map), `delta` (the length of the coefficients) and `scratch` (`5*top+3` items). | The coefficients after the repeats. |
| `spin_synthesis_u(spin, coefficients, std_dev, top, n_side)` | It builds the spin map like `spin_synthesis` and also gives the variance of each pixel. You need it when your coefficients have errors. The float form shares this line and uses float values. | The inputs of [`spin_synthesis`](#spin_synthesis), and `std_dev`: one non-negative value, or `2 * (top+1)^2` values (real and imaginary for each coefficient in turn). `variance`: an output slice of `ComplexVariance` with the length of the map. | The map with the same bits as [`spin_synthesis`](#spin_synthesis), and for each pixel the variance of the real part, of the imaginary part and their covariance. |
| `spin_analysis_u(spin, map, std_dev, n_side, top)` | It finds the spin coefficients like `spin_analysis` and also gives the variance of each one. You need it when the pixels of your map have errors. The float form shares this line and uses float values. | The inputs of [`spin_analysis`](#spin_analysis), and `std_dev`: one non-negative value, or `2 * 12 * n_side^2` values (real and imaginary for each pixel in turn). `variance`: an output slice of `ComplexVariance` with the length of the coefficients. | The coefficients with the same bits as [`spin_analysis`](#spin_analysis), and for each one the variance of the real part, of the imaginary part and their covariance. |
| `polar(value, variance)` | It turns a complex number and its uncertainty into a size and an angle, each with its own uncertainty. You need it when you want the amplitude and the phase of one coefficient. The float form shares this line and uses float values. | `value`: a finite `Complex`. `variance`: a `ComplexVariance` with finite values and non-negative variances. | A `Polar` value: the amplitude, its standard uncertainty, the phase in radians from `-pi` to `pi`, and its standard uncertainty in radians. |
| `grid_scratch_len(grid, top)` | It tells how many work slots a transform needs for a given grid and top degree. Call it before you make the scratch buffer. It is a method of `Grid`. The float form shares this line and uses float values. | `self`: a `Grid` (a ring family with its ring count, and the number of longitudes). `top`: the top degree, at most `MAX_DEGREE`. | The number of real slots, `2*rings + top+1 + 2*n + 4*next_power_of_two(2*n-1)`, where `n` is the number of longitudes. The same number serves for all transforms, with or without uncertainty. |
| `vector_work_len(top, n_side)` | It gives the size of the complex work buffer for the vector functions. The float form shares this line and uses float values. | `top`, `n_side`. | `2 * (12 n_side^2 + (top+1)^2)`. |
| `vector_synthesis(gradient, curl, top, radius, n_side)` | It builds the north and east maps of a tangent field from gradient and curl coefficients. The float form shares this line and uses float values. | `gradient`, `curl`: coefficients of `S` and `T` ((top+1)(top+2)/2 items); `top` (at most 4096); `radius` (finite, above 0); `n_side` (1 to 4096); `north`, `east`: maps of `12 n_side^2` items; `buffers`. | The maps, in the unit of the field. Sign: spin-1 field `v_n - i v_e` has coefficients `sqrt(l(l+1)) (S + iT) / R`. |
| `gradient_field(coefficients, top, radius, n_side)` | Same as `vector_synthesis` with no curl part: the gradient of a scalar field `S`, in units of `S` per length. The float form shares this line and uses float values. | `coefficients`, `top`, `radius`, `n_side`, `north`, `east`, `buffers`. | `north`, `east`, `work`, `scratch` |
| `vector_analysis(north, east, n_side, top, radius, iterations)` | It finds the gradient and curl coefficients of a wind field. It reverses `vector_synthesis` (tested to 1e-4 of the largest value after refinement). The float form shares this line and uses float values. | `wind: Wind { north, east }`, `n_side`, `top`, `radius`, `iterations` (refinement passes), `gradient`, `curl` (outputs), `buffers`. | `gradient`, `curl`, `work`, `scratch` |
| `divergence(north, east, n_side, top, radius, iterations)` | It gives the coefficients of the divergence of a wind field, in field unit per length. It is the Laplacian of the gradient part. The float form shares this line and uses float values. | as `vector_analysis` with one output `out`. | `out`, `work`, `scratch` |
| `vertical_curl(north, east, n_side, top, radius, iterations)` | It gives the coefficients of the vertical curl of a wind field. Solid-body rotation `omega` has curl `2 omega cos(theta)`. The float form shares this line and uses float values. | as `divergence`. | `out`, `work`, `scratch` |
| `laplacian(top, radius)` | It multiplies each coefficient of degree `l` by `-l(l+1)/R^2`, in place. The float form shares this line and uses float values. The uncertain form `laplacian_u` has its own line. | `coefficients`, `top`, `radius` (finite, above 0). | `coefficients` |
| `inverse_laplacian(top, radius)` | It divides by `-l(l+1)/R^2`. Degree 0 has no inverse and is set to zero (the mean is lost). The float form shares this line and uses float values. The uncertain form `inverse_laplacian_u` has its own line. | `top`, `radius` | `coefficients` |
| `gaussian_smooth(top, radius, sigma)` | It multiplies degree `l` by `exp(-l(l+1) sigma^2 / (2 R^2))`, a Gaussian of width `sigma` (a length) on the sphere. The float form shares this line and uses float values. The uncertain form `gaussian_smooth_u` has its own line. | `coefficients`, `top`, `radius`, `sigma` (finite, 0 or more). | `coefficients` |
| `laplacian_u(std_dev, top, radius)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. The float form shares this line and uses float values. | `std_dev`, `top`, `radius` | `coefficients`, `uncertainty` |
| `inverse_laplacian_u(std_dev, top, radius)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. The float form shares this line and uses float values. | `std_dev`, `top`, `radius` | `coefficients`, `uncertainty` |
| `gaussian_smooth_u(std_dev, top, radius, sigma)` | The same, with the variance of each coefficient (exact for a diagonal linear operator). Extra inputs: `std_dev` (per coefficient), `uncertainty: &mut [ComplexVariance]`. The float form shares this line and uses float values. | `std_dev`, `top`, `radius`, `sigma` | `coefficients`, `uncertainty` |
| `wigner_3j(j1, j2, j3, m1, m2, m3)` | It gives the Wigner 3j symbol `(j1 j2 j3; m1 m2 m3)`. This number says how three angular momenta couple to zero total. The float form shares this line and uses float values. | `j1`, `j2` at most 1023, `j3` at most 2046, and the orders `m1`, `m2`, `m3` with `/m/ <= j` for each column. | The symbol in `f32` or `f64`. It is 0 when `m1 + m2 + m3` is not 0 or `j3` is outside `/j1 - j2/ ..= j1 + j2`. |
| `wigner_3j_range(j1, j2, m1, m2)` | It gives the smallest third degree and the number of third degrees of one family. Use the count as the length of `out` for `wigner_3j_all`. The float form shares this line and uses float values. | `j1`, `j2` (at most 1023), `m1`, `m2` (`/m/ <= j`). | `(j3_min, count)`. |
| `wigner_3j_all(j1, j2, m1, m2)` | It fills the symbols of all allowed third degrees in one call. It is the fast way to get many values. The float form shares this line and uses float values. | `j1`, `j2`, `m1`, `m2` as above. `out`: a slice with exactly `count` items. | `out[i]` is `(j1 j2 j3; m1 m2 -m1-m2)` for `j3 = j3_min + i`. The call returns `j3_min`. |
| `clebsch_gordan(j1, m1, j2, m2, j, m)` | It gives the Clebsch-Gordan coefficient `<j1 m1 j2 m2 / j m>`: the share of the coupled state `/j m>` in the product state `/j1 m1>/j2 m2>`. The float form shares this line and uses float values. | `j1`, `j2` at most 1023, `j` at most 2046, and orders with `/m/ <= j` for each state. | `(-1)^(j1 - j2 + m) sqrt(2j + 1) (j1 j2 j; m1 m2 -m)`, with the sign rule of Condon and Shortley. It is 0 when `m1 + m2 != m` or the triangle rule fails. |
| `gaunt(l1, l2, l3, m1, m2, m3)` | It gives the integral over the sphere of three spherical harmonics. You need it for the product of two patterns. The float form shares this line and uses float values. | `l1`, `l2` at most 1023, `l3` at most 2046, orders with `/m/ <= l`. | The integral of `Y(l1,m1) Y(l2,m2) Y(l3,m3)`, with no conjugate. It is 0 when the orders do not sum to 0, the triangle rule fails or `l1 + l2 + l3` is odd. |
| `mask_coupling(w, top)` | It builds the matrix that tells how much power of degree `l2` leaks into degree `l1` because of the mask. The float form shares this line and uses float values. | `w`: the mask spectrum `W(l)`, finite, not negative, at least one value; give it up to degree `2 * top` (missing degrees count as 0). `top`: the largest degree, at most 1023. `out`: `(top + 1)^2` values. | `out[l1 * (top + 1) + l2]` is `M(l1, l2)`, without a unit. A mask equal to 1 gives the unit matrix. |
| `bin_matrix(m, top, edges)` | It merges the matrix into bands of degrees, so the problem is small and can be solved. The float form shares this line and uses float values. | `m`: the matrix of `mask_coupling`. `top`. `edges`: rising bin edges; bin `b` holds the degrees `edges[b] .. edges[b + 1]`, and the last edge is at most `top + 1`. `out`: `(edges.len() - 1)^2` values. | `K(b, c)`, the mean over the degrees of bin `b` of the sum of `M(l1, l2)` over the degrees of bin `c`. The true spectrum is taken as constant inside a bin. |
| `bin_spectrum(c, edges)` | It averages a spectrum over the same bands. The float form shares this line and uses float values. | `c`: a spectrum. `edges` as above, with a last edge at most `c.len()`. `out`: one value for each bin. | the mean of `c[l]` in each bin, in the unit of `c`. |
| `decouple_work_len(n)` | It calls the C library. The float form shares this line and uses float values. | `n` | `out` |
| `decouple(k, n, c)` | It solves for the binned spectrum of the sky from the binned spectrum of the masked field. The float form shares this line and uses float values. The uncertain form `decouple_u` has its own line. | `k`: the binned matrix (`n` by `n`). `n`. `c`: the binned spectrum of the masked field (`n` values). `work`: `decouple_work_len(n)` values of `f64`. `out`: `n` values. | `x` with `K x = c`, in the unit of `c`. The solve uses `f64`. |
| `decouple_u(k, n, c, std_dev)` | It does the same as `decouple` and also gives the uncertainty of each result. The float form shares this line and uses float values. | As `decouple`, plus `std_dev`: one standard uncertainty for each `c` value (finite, not negative, independent), and `uncertainty`: `n` values. | The values of `decouple` (same bits) and `u(x_i)^2 = sum over j of (K^-1)_ij^2 u(c_j)^2`. The rule is exact for this linear solve. `K` is taken as exact, and cosmic variance is not included. |
| `apodised_cap(theta, radius, width)` | It gives the value of a smooth round mask at one colatitude. The float form shares this line and uses float values. | `theta` in `[0, pi]`, `radius` in `(0, pi]`, `width` in `[0, radius]`, all in radians. The cap is centred on the pole. | 1 for `theta <= radius - width`, 0 for `theta >= radius`, and `(1 + cos(pi (theta - radius + width) / width)) / 2` between. No unit. |
| `apodised_cap_work_len(top)` | It calls the C library. The float form shares this line and uses float values. | `top` | `out` |
| `apodised_cap_spectrum(radius, width, top)` | It gives `W(l)` of that cap, ready for `mask_coupling`. The float form shares this line and uses float values. | `radius`, `width` as above. `top`: at most 2046 (use `2 * top` of the data). `work`: `apodised_cap_work_len(top)` values of `f64`. `out`: `top + 1` values. | `W(l)` for `l = 0 ..= top`, from Gauss-Legendre quadrature in `theta` on the two smooth pieces of the mask (`2 top + 32` nodes each). |
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

## Forms with uncertainty that are not in this language yet

| Function | Reason |
| --- | --- |
| `bin_spectrum_u(c, edges)` | Not in this language: `bin_spectrum_u`. The measured Rust form has its own binding task. |

<!-- user-page -->
