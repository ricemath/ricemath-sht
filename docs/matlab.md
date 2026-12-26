# ricemath-sht for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

This library turns a map on a sphere, such as a map of the sky or of the Earth, into a short list of smooth wave patterns, and turns the patterns back into a map. It can also turn the patterns, measure how strong each size of pattern is, work with spin fields, and carry measurement errors through each step. In MATLAB and Octave, each function is `ricemath.sht.<name>`. Each number comes from the C library. For the long explanation of the words, see [functions.md](pages/functions.md).

## Install

Use it from a clone of the repository.

**With Octave 8 or later.** Build the C library and the MEX file, then add the folders to the path:

```text
cargo build --offline --release -p ricemath-sht-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sht_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sht_mex.mex
```

```matlab
addpath("matlab/src", "matlab/generated", "target/matlab");
```

To make an Octave package, call `build_pkg` from the folder `matlab/pkg`. It writes `ricemath-sht-<version>.tar.gz` in the folder that you give. It writes nothing into the repository. Then install it:

```matlab
addpath("matlab/pkg");
tarball = build_pkg("/tmp/ricemath-out", "target/matlab/ricemath_sht_mex.mex");
pkg install -local ricemath-sht-0.1.0.tar.gz
pkg load ricemath-sht
```

Make the folder `/tmp/ricemath-out` first. Use the full path of the archive that `build_pkg` returns.

**With MATLAB.** Build the MEX file with the C compiler that MATLAB knows. The gate of the repository does not run this step, because it has no MATLAB licence. The tool `checkcode` is a step for the owner.

```text
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sht_capi.a -output ricemath_sht_mex
```

## Quick start

Copy this script. It makes four calls and one error. The error uses the two-output form: the call gives an empty result and a structure, and it does not throw.

```matlab
% EXAMPLE Typical calls of ricemath-sht from Octave or MATLAB, and one error.
%
%   Run it with: addpath('matlab/src', 'matlab/generated', 'target/matlab');
%   then: source('matlab/examples/example.m') in Octave, or run it in MATLAB.
%
%   Copyright (c) 2026 Kevin J. Rice
[z, w] = ricemath.sht.gauss_legendre_rings(2);
fprintf('rings: z = %.12g %.12g, w = %.12g %.12g\n', z, w);
fprintf('legendre_value(0, 1, 0.5) = %.12g\n', ricemath.sht.legendre_value(0, 1, 0.5));
fprintf('coefficient_index(3, 2, 1) = %.12g\n', ricemath.sht.coefficient_index(3, 2, 1));
d = ricemath.sht.wigner_d(1, 0.5);
fprintf('wigner_d(1, 0.5), centre element = %.12g\n', d(5));
[value, err] = ricemath_sht_call('legendre_value', 5, 3, 0.5);
fprintf('error: empty = %d, status = %d, kind = %s, message = %s\n', ...
        isempty(value), err.status, err.kind_name, err.message);
```

<!-- expected output of matlab/examples/example.m -->

```text
rings: z = 0.57735026919 -0.57735026919, w = 1 1
legendre_value(0, 1, 0.5) = 0.244301255951
coefficient_index(3, 2, 1) = 5
wigner_d(1, 0.5), centre element = 0.87758256189
error: empty = 1, status = 1, kind = invalid, message = degree: must not be below m
```

## Functions

Each function has a double form and a single form. If one input is `single`, the C single-precision export runs and the result is `single`. The C export of a double call is `rm_sht_<name>`. The single export has the suffix `_f32`.

| Function | C export | Call | Result |
| --- | --- | --- | --- |
| [`analysis`](#analysis) | `rm_sht_analysis` | `coefficients = ricemath.sht.analysis(map, grid_kind, grid_count, grid_longitudes, top)` | coefficients |
| [`analysis_u`](#analysis_u) | `rm_sht_analysis_u` | `[coefficients, variance] = ricemath.sht.analysis_u(map, std_dev, grid_kind, grid_count, grid_longitudes, top)` | coefficients, variance |
| [`apodised_cap_spectrum`](#apodised_cap_spectrum) | `rm_sht_apodised_cap_spectrum` | `out = ricemath.sht.apodised_cap_spectrum(radius, width, top)` | out |
| [`bin_matrix`](#bin_matrix) | `rm_sht_bin_matrix` | `out = ricemath.sht.bin_matrix(m, top, edges)` | out |
| [`bin_spectrum`](#bin_spectrum) | `rm_sht_bin_spectrum` | `out = ricemath.sht.bin_spectrum(c, edges)` | out |
| [`clebsch_gordan`](#clebsch_gordan) | `rm_sht_clebsch_gordan` | `out = ricemath.sht.clebsch_gordan(j1, m1, j2, m2, j, m)` | out |
| [`coefficient_index`](#coefficient_index) | `rm_sht_coefficient_index` | `out = ricemath.sht.coefficient_index(top, l, m)` | out |
| [`decouple`](#decouple) | `rm_sht_decouple` | `out = ricemath.sht.decouple(k, n, c)` | out |
| [`decouple_u`](#decouple_u) | `rm_sht_decouple_u` | `[out, uncertainty] = ricemath.sht.decouple_u(k, n, c, std_dev)` | out, uncertainty |
| [`divergence`](#divergence) | `rm_sht_divergence` | `out = ricemath.sht.divergence(north, east, n_side, top, radius, iterations)` | out |
| [`equal_area_pixels`](#equal_area_pixels) | `rm_sht_equal_area_pixels` | `out = ricemath.sht.equal_area_pixels(n_side)` | out |
| [`equal_area_rings`](#equal_area_rings) | `rm_sht_equal_area_rings` | `out = ricemath.sht.equal_area_rings(n_side)` | out |
| [`gaunt`](#gaunt) | `rm_sht_gaunt` | `out = ricemath.sht.gaunt(l1, l2, l3, m1, m2, m3)` | out |
| [`gauss_legendre_rings`](#gauss_legendre_rings) | `rm_sht_gauss_legendre_rings` | `[cosines, weights] = ricemath.sht.gauss_legendre_rings(count)` | cosines, weights |
| [`gaussian_smooth`](#gaussian_smooth) | `rm_sht_gaussian_smooth` | `coefficients = ricemath.sht.gaussian_smooth(coefficients, top, radius, sigma)` | coefficients |
| [`gaussian_smooth_u`](#gaussian_smooth_u) | `rm_sht_gaussian_smooth_u` | `[coefficients, uncertainty] = ricemath.sht.gaussian_smooth_u(coefficients, std_dev, top, radius, sigma)` | coefficients, uncertainty |
| [`gradient_field`](#gradient_field) | `rm_sht_gradient_field` | `[north, east] = ricemath.sht.gradient_field(coefficients, top, radius, n_side)` | north, east |
| [`grid_scratch_len`](#grid_scratch_len) | `rm_sht_grid_scratch_len` | `out = ricemath.sht.grid_scratch_len(grid_kind, grid_count, grid_longitudes, top)` | out |
| [`inverse_laplacian`](#inverse_laplacian) | `rm_sht_inverse_laplacian` | `coefficients = ricemath.sht.inverse_laplacian(coefficients, top, radius)` | coefficients |
| [`inverse_laplacian_u`](#inverse_laplacian_u) | `rm_sht_inverse_laplacian_u` | `[coefficients, uncertainty] = ricemath.sht.inverse_laplacian_u(coefficients, std_dev, top, radius)` | coefficients, uncertainty |
| [`laplacian`](#laplacian) | `rm_sht_laplacian` | `coefficients = ricemath.sht.laplacian(coefficients, top, radius)` | coefficients |
| [`laplacian_u`](#laplacian_u) | `rm_sht_laplacian_u` | `[coefficients, uncertainty] = ricemath.sht.laplacian_u(coefficients, std_dev, top, radius)` | coefficients, uncertainty |
| [`legendre_column`](#legendre_column) | `rm_sht_legendre_column` | `out = ricemath.sht.legendre_column(m, cosine, len)` | out |
| [`legendre_value`](#legendre_value) | `rm_sht_legendre_value` | `out = ricemath.sht.legendre_value(m, degree, x)` | out |
| [`mask_coupling`](#mask_coupling) | `rm_sht_mask_coupling` | `out = ricemath.sht.mask_coupling(w, top)` | out |
| [`polar`](#polar) | `rm_sht_polar` | `out = ricemath.sht.polar(value_re, value_im, variance_re, variance_im, variance_covariance)` | out |
| [`power_spectrum`](#power_spectrum) | `rm_sht_power_spectrum` | `out = ricemath.sht.power_spectrum(coefficients, top)` | out |
| [`power_spectrum_u`](#power_spectrum_u) | `rm_sht_power_spectrum_u` | `[out, uncertainty, noise_bias] = ricemath.sht.power_spectrum_u(coefficients, std_dev, top)` | out, uncertainty, noise_bias |
| [`ring_weights`](#ring_weights) | `rm_sht_ring_weights` | `[cosines, weights] = ricemath.sht.ring_weights(rings_kind, rings_count, rings_longitudes)` | cosines, weights |
| [`rotate`](#rotate) | `rm_sht_rotate` | `coefficients = ricemath.sht.rotate(coefficients, top, alpha, beta, gamma)` | coefficients |
| [`rotate_u`](#rotate_u) | `rm_sht_rotate_u` | `[coefficients, uncertainty] = ricemath.sht.rotate_u(coefficients, std_dev, top, alpha, beta, gamma)` | coefficients, uncertainty |
| [`spin_analysis`](#spin_analysis) | `rm_sht_spin_analysis` | `coefficients = ricemath.sht.spin_analysis(spin, map, n_side, top)` | coefficients |
| [`spin_analysis_refined`](#spin_analysis_refined) | `rm_sht_spin_analysis_refined` | `[coefficients, residual, delta] = ricemath.sht.spin_analysis_refined(spin, map, n_side, top, iterations)` | coefficients, residual, delta |
| [`spin_analysis_u`](#spin_analysis_u) | `rm_sht_spin_analysis_u` | `[coefficients, variance] = ricemath.sht.spin_analysis_u(spin, map, std_dev, n_side, top)` | coefficients, variance |
| [`spin_coefficient_index`](#spin_coefficient_index) | `rm_sht_spin_coefficient_index` | `out = ricemath.sht.spin_coefficient_index(top, l, m)` | out |
| [`spin_column`](#spin_column) | `rm_sht_spin_column` | `out = ricemath.sht.spin_column(spin, m, theta, len)` | out |
| [`spin_scratch_len`](#spin_scratch_len) | `rm_sht_spin_scratch_len` | `out = ricemath.sht.spin_scratch_len(top)` | out |
| [`spin_synthesis`](#spin_synthesis) | `rm_sht_spin_synthesis` | `map = ricemath.sht.spin_synthesis(spin, coefficients, top, n_side)` | map |
| [`spin_synthesis_u`](#spin_synthesis_u) | `rm_sht_spin_synthesis_u` | `[map, variance] = ricemath.sht.spin_synthesis_u(spin, coefficients, std_dev, top, n_side)` | map, variance |
| [`spin_value`](#spin_value) | `rm_sht_spin_value` | `out = ricemath.sht.spin_value(spin, m, degree, theta)` | out |
| [`synthesis`](#synthesis) | `rm_sht_synthesis` | `map = ricemath.sht.synthesis(coefficients, top, grid_kind, grid_count, grid_longitudes)` | map |
| [`synthesis_at`](#synthesis_at) | `rm_sht_synthesis_at` | `out = ricemath.sht.synthesis_at(coefficients, top, longitude, cosine)` | out |
| [`synthesis_u`](#synthesis_u) | `rm_sht_synthesis_u` | `[map, uncertainty] = ricemath.sht.synthesis_u(coefficients, std_dev, top, grid_kind, grid_count, grid_longitudes)` | map, uncertainty |
| [`vector_analysis`](#vector_analysis) | `rm_sht_vector_analysis` | `[gradient, curl] = ricemath.sht.vector_analysis(north, east, n_side, top, radius, iterations)` | gradient, curl |
| [`vector_synthesis`](#vector_synthesis) | `rm_sht_vector_synthesis` | `[north, east] = ricemath.sht.vector_synthesis(gradient, curl, top, radius, n_side)` | north, east |
| [`version`](#version) | `rm_sht_version` | `out = ricemath.sht.version()` | out |
| [`vertical_curl`](#vertical_curl) | `rm_sht_vertical_curl` | `out = ricemath.sht.vertical_curl(north, east, n_side, top, radius, iterations)` | out |
| [`wigner_3j`](#wigner_3j) | `rm_sht_wigner_3j` | `out = ricemath.sht.wigner_3j(j1, j2, j3, m1, m2, m3)` | out |
| [`wigner_3j_all`](#wigner_3j_all) | `rm_sht_wigner_3j_all` | `[out, first] = ricemath.sht.wigner_3j_all(j1, j2, m1, m2)` | out, first |
| [`wigner_3j_range`](#wigner_3j_range) | `rm_sht_wigner_3j_range` | `out = ricemath.sht.wigner_3j_range(j1, j2, m1, m2)` | out |
| [`wigner_d`](#wigner_d) | `rm_sht_wigner_d` | `out = ricemath.sht.wigner_d(l, beta)` | out |

### `analysis`

**In plain words:** Writes the nonnegative-order harmonic coefficients of a real map.

**Call:** `coefficients = ricemath.sht.analysis(map, grid_kind, grid_count, grid_longitudes, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `map` | real vector (may be empty) | sample units | Map samples, ring first and then longitude. | may be empty |
| `grid_kind` | integer scalar | count | Grid family: 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy. | whole number |
| `grid_count` | nonnegative integer scalar | count | Number of rings. | 0 or more |
| `grid_longitudes` | nonnegative integer scalar | count | Samples on each ring. | 0 or more |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |

**Result:** `coefficients`: complex column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
m = [0.5; -0.25; 1; 0.125; 0.75; -1];
a = ricemath.sht.analysis(m, 0, 2, 3, 1);
disp(a.')
```

Output:

```text
   0.6647 +      0i   0.8124 +      0i  -0.2216 + 0.2558i
```

**Method:** The wrapper calls the C export `rm_sht_analysis` and does no arithmetic of its own.

### `analysis_u`

**In plain words:** Writes analysis values and complex variances and covariances.

**Call:** `[coefficients, variance] = ricemath.sht.analysis_u(map, std_dev, grid_kind, grid_count, grid_longitudes, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `map` | real vector (may be empty) | sample units | Map samples, ring first and then longitude. | may be empty |
| `std_dev` | real vector (may be empty) | sample units | Standard uncertainty of each input sample (a scalar applies to all). | may be empty |
| `grid_kind` | integer scalar | count | Grid family: 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy. | whole number |
| `grid_count` | nonnegative integer scalar | count | Number of rings. | 0 or more |
| `grid_longitudes` | nonnegative integer scalar | count | Samples on each ring. | 0 or more |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |

**Result:** `coefficients`: complex column vector; `variance`: n-by-3 array of variance of re, variance of im and covariance.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
m = [0.5; -0.25; 1; 0.125; 0.75; -1];
[a, v] = ricemath.sht.analysis_u(m, 0.01, 0, 2, 3, 1);
disp(v)
```

Output:

```text
   2.0944e-04            0            0
   2.0944e-04            0            0
   1.0472e-04   1.0472e-04  -1.7412e-20
```

**Method:** The wrapper calls the C export `rm_sht_analysis_u` and does no arithmetic of its own.

### `bin_matrix`

**In plain words:** Bins a coupling matrix by the degree edges.

**Call:** `out = ricemath.sht.bin_matrix(m, top, edges)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | real vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `edges` | vector of nonnegative integers (may be empty) | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_bin_matrix` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `bin_spectrum`

**In plain words:** Averages a spectrum over the degree edges.

**Call:** `out = ricemath.sht.bin_spectrum(c, edges)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | real vector (may be empty) | sample units | See the C export. | finite |
| `edges` | vector of nonnegative integers (may be empty) | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_bin_spectrum` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `clebsch_gordan`

**In plain words:** Returns one Clebsch-Gordan coefficient.

**Call:** `out = ricemath.sht.clebsch_gordan(j1, m1, j2, m2, j, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | nonnegative integer scalar | count | See the C export. | whole number |
| `m1` | integer scalar (may be negative) | count | See the C export. | whole number |
| `j2` | nonnegative integer scalar | count | See the C export. | whole number |
| `m2` | integer scalar (may be negative) | count | See the C export. | whole number |
| `j` | nonnegative integer scalar | count | See the C export. | whole number |
| `m` | integer scalar (may be negative) | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_clebsch_gordan` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `coefficient_index`

**In plain words:** Returns the index in order-first triangular storage. Orders are nonnegative.

**Call:** `out = ricemath.sht.coefficient_index(top, l, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | nonnegative integer array | count | Highest degree. | 0 or more |
| `l` | nonnegative integer array | count | Degree of the harmonic, or the matrix size parameter. | 0 or more |
| `m` | nonnegative integer array | count | Order of the harmonic. | 0 or more |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.coefficient_index(3, 2, 1))
```

Output:

```text
5
```

**Method:** The wrapper calls the C export `rm_sht_coefficient_index` and does no arithmetic of its own.

### `divergence`

**In plain words:** Writes the coefficients of the divergence of a wind map.

**Call:** `out = ricemath.sht.divergence(north, east, n_side, top, radius, iterations)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | real vector (may be empty) | sample units | See the C export. | finite |
| `east` | real vector (may be empty) | sample units | See the C export. | finite |
| `n_side` | nonnegative integer scalar | count | See the C export. | whole number |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |
| `iterations` | nonnegative integer scalar | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_divergence` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `equal_area_pixels`

**In plain words:** Returns the number of pixels, 12 * n_side squared.

**Call:** `out = ricemath.sht.equal_area_pixels(n_side)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_side` | nonnegative integer array | count | Resolution of the equal-area grid. | 0 or more |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.equal_area_pixels(2))
```

Output:

```text
48
```

**Method:** The wrapper calls the C export `rm_sht_equal_area_pixels` and does no arithmetic of its own.

### `equal_area_rings`

**In plain words:** Writes triples of cosine, pixel count and first longitude in radians.

**Call:** `out = ricemath.sht.equal_area_rings(n_side)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_side` | nonnegative integer scalar | count | Resolution of the equal-area grid. | 0 or more |

**Result:** `out`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(reshape(ricemath.sht.equal_area_rings(1), 3, [])')
```

Output:

```text
   0.6667   4.0000   0.7854
        0   4.0000        0
  -0.6667   4.0000   0.7854
```

**Method:** The wrapper calls the C export `rm_sht_equal_area_rings` and does no arithmetic of its own.

### `gaunt`

**In plain words:** Returns the Gaunt coefficient of three spherical harmonics.

**Call:** `out = ricemath.sht.gaunt(l1, l2, l3, m1, m2, m3)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l1` | nonnegative integer scalar | count | See the C export. | whole number |
| `l2` | nonnegative integer scalar | count | See the C export. | whole number |
| `l3` | nonnegative integer scalar | count | See the C export. | whole number |
| `m1` | integer scalar (may be negative) | count | See the C export. | whole number |
| `m2` | integer scalar (may be negative) | count | See the C export. | whole number |
| `m3` | integer scalar (may be negative) | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_gaunt` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `gauss_legendre_rings`

**In plain words:** Writes ring cosines and quadrature weights. Both buffers have the same length.

**Call:** `[cosines, weights] = ricemath.sht.gauss_legendre_rings(count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `count` | nonnegative integer scalar | count | Number of rings. | 0 or more |

**Result:** `cosines`: column vector; `weights`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
[z, w] = ricemath.sht.gauss_legendre_rings(3);
disp(z')
disp(w')
```

Output:

```text
   0.7746        0  -0.7746
   0.5556   0.8889   0.5556
```

**Method:** The wrapper calls the C export `rm_sht_gauss_legendre_rings` and does no arithmetic of its own.

### `gaussian_smooth`

**In plain words:** Smooths the coefficients with a Gaussian of width `sigma` in radians, in place.

**Call:** `coefficients = ricemath.sht.gaussian_smooth(coefficients, top, radius, sigma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |
| `sigma` | real scalar | sample units | See the C export. | finite |

**Result:** `coefficients`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_gaussian_smooth` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `gaussian_smooth_u`

**In plain words:** Like rm_sht_gaussian_smooth, with exact variances.

**Call:** `[coefficients, uncertainty] = ricemath.sht.gaussian_smooth_u(coefficients, std_dev, top, radius, sigma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | See the C export. | finite |
| `std_dev` | real vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |
| `sigma` | real scalar | sample units | See the C export. | finite |

**Result:** `coefficients`, `uncertainty`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_gaussian_smooth_u` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `gradient_field`

**In plain words:** Writes the north and east parts of the gradient of a scalar field.

**Call:** `[north, east] = ricemath.sht.gradient_field(coefficients, top, radius, n_side)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |
| `n_side` | nonnegative integer scalar | count | See the C export. | whole number |

**Result:** `north`, `east`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_gradient_field` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `grid_scratch_len`

**In plain words:** Returns the required real-transform scratch length in real elements.

**Call:** `out = ricemath.sht.grid_scratch_len(grid_kind, grid_count, grid_longitudes, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `grid_kind` | integer array | count | Grid family: 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy. | whole number |
| `grid_count` | nonnegative integer array | count | Number of rings. | 0 or more |
| `grid_longitudes` | nonnegative integer array | count | Samples on each ring. | 0 or more |
| `top` | nonnegative integer array | count | Highest degree. | 0 or more |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.grid_scratch_len(0, 2, 3, 1))
```

Output:

```text
82
```

**Method:** The wrapper calls the C export `rm_sht_grid_scratch_len` and does no arithmetic of its own.

### `inverse_laplacian`

**In plain words:** Divides each coefficient by the Laplace eigenvalue, in place. Degree 0 becomes zero.

**Call:** `coefficients = ricemath.sht.inverse_laplacian(coefficients, top, radius)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |

**Result:** `coefficients`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_inverse_laplacian` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `inverse_laplacian_u`

**In plain words:** Like rm_sht_inverse_laplacian, with exact variances.

**Call:** `[coefficients, uncertainty] = ricemath.sht.inverse_laplacian_u(coefficients, std_dev, top, radius)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | See the C export. | finite |
| `std_dev` | real vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |

**Result:** `coefficients`, `uncertainty`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_inverse_laplacian_u` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `laplacian`

**In plain words:** Multiplies each coefficient by the Laplace eigenvalue, in place.

**Call:** `coefficients = ricemath.sht.laplacian(coefficients, top, radius)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |

**Result:** `coefficients`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_laplacian` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `laplacian_u`

**In plain words:** Like rm_sht_laplacian, with exact variances.

**Call:** `[coefficients, uncertainty] = ricemath.sht.laplacian_u(coefficients, std_dev, top, radius)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | See the C export. | finite |
| `std_dev` | real vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |

**Result:** `coefficients`, `uncertainty`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_laplacian_u` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `legendre_column`

**In plain words:** Writes degrees m through m + out.len - 1. Input cosine is dimensionless.

**Call:** `out = ricemath.sht.legendre_column(m, cosine, len)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | nonnegative integer scalar | count | Order of the harmonic. | 0 or more |
| `cosine` | real scalar | dimensionless | Cosine of the colatitude. | any finite value |
| `len` | nonnegative integer scalar | count | Number of values to write. | 0 or more |

**Result:** `out`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.legendre_column(1, 0.5, 3)')
```

Output:

```text
  -0.299207  -0.334523  -0.069971
```

**Method:** The wrapper calls the C export `rm_sht_legendre_column` and does no arithmetic of its own.

### `legendre_value`

**In plain words:** Returns the normalized associated Legendre value at cosine x.

**Call:** `out = ricemath.sht.legendre_value(m, degree, x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | nonnegative integer array | count | Order of the harmonic. | 0 or more |
| `degree` | nonnegative integer array | count | Degree of the harmonic. | 0 or more |
| `x` | real array | dimensionless | Cosine of the colatitude. | any finite value |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.legendre_value(2, 3, 0.5))
```

Output:

```text
0.3832
```

**Method:** The wrapper calls the C export `rm_sht_legendre_value` and does no arithmetic of its own.

### `mask_coupling`

**In plain words:** Writes the mode-coupling matrix of a mask power spectrum `w`, row by row.

**Call:** `out = ricemath.sht.mask_coupling(w, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | real vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_mask_coupling` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `polar`

**In plain words:** Returns amplitude, phase, and their standard uncertainties. Phase is in radians.

**Call:** `out = ricemath.sht.polar(value_re, value_im, variance_re, variance_im, variance_covariance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value_re` | real array | sample units | Real part of the value. | any finite value |
| `value_im` | real array | sample units | Imaginary part of the value. | any finite value |
| `variance_re` | real array | sample units | Variance of the real part. | any finite value |
| `variance_im` | real array | sample units | Variance of the imaginary part. | any finite value |
| `variance_covariance` | real array | sample units | Covariance of real and imaginary part. | any finite value |

**Result:** `out`: struct with fields amplitude, amplitude_std_dev, phase, phase_std_dev (phase in radians), each an array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
p = ricemath.sht.polar(3, 4, 0.01, 0.01, 0);
disp(p.amplitude); disp(p.phase)
```

Output:

```text
5
0.9273
```

**Method:** The wrapper calls the C export `rm_sht_polar` and does no arithmetic of its own.

### `power_spectrum`

**In plain words:** Writes power at each degree. Its unit is the squared coefficient unit.

**Call:** `out = ricemath.sht.power_spectrum(coefficients, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |

**Result:** `out`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
c = [1; 0.5; complex(0.25, 0.125)];
disp(ricemath.sht.power_spectrum(c, 1)')
```

Output:

```text
   1.0000   0.1354
```

**Method:** The wrapper calls the C export `rm_sht_power_spectrum` and does no arithmetic of its own.

### `power_spectrum_u`

**In plain words:** Writes power, standard uncertainty, and additive noise bias.

**Call:** `[out, uncertainty, noise_bias] = ricemath.sht.power_spectrum_u(coefficients, std_dev, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `std_dev` | real vector (may be empty) | sample units | Standard uncertainty of each input sample (a scalar applies to all). | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |

**Result:** `out`: column vector; `uncertainty`: column vector; `noise_bias`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
c = [1; 0.5; complex(0.25, 0.125)];
[p, e, b] = ricemath.sht.power_spectrum_u(c, 0.01, 1);
disp(p'); disp(e'); disp(b')
```

Output:

```text
   1.0000   0.1354
   2.0000e-02   5.0000e-03
   1.0000e-04   1.6667e-04
```

**Method:** The wrapper calls the C export `rm_sht_power_spectrum_u` and does no arithmetic of its own.

### `ring_weights`

**In plain words:** Writes ring cosines and quadrature weights for the selected family.

**Call:** `[cosines, weights] = ricemath.sht.ring_weights(rings_kind, rings_count, rings_longitudes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rings_kind` | integer scalar | count | Grid family: 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy. | whole number |
| `rings_count` | nonnegative integer scalar | count | Number of rings. | 0 or more |
| `rings_longitudes` | nonnegative integer scalar | count | Samples on each ring (ring_weights ignores it). | 0 or more |

**Result:** `cosines`: column vector; `weights`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
[z, w] = ricemath.sht.ring_weights(1, 4, 0);
disp(z')
disp(w')
```

Output:

```text
   1.0000   0.5000  -0.5000  -1.0000
   0.1111   0.8889   0.8889   0.1111
```

**Method:** The wrapper calls the C export `rm_sht_ring_weights` and does no arithmetic of its own.

### `rotate`

**In plain words:** Rotates coefficients in place. Euler angles alpha, beta and gamma are in radians.

**Call:** `coefficients = ricemath.sht.rotate(coefficients, top, alpha, beta, gamma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |
| `alpha` | real scalar | radians | First Euler angle. | any finite value |
| `beta` | real scalar | radians | Second Euler angle. | any finite value |
| `gamma` | real scalar | radians | Third Euler angle. | any finite value |

**Result:** `coefficients`: complex column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
c = [1; 0.5; complex(0.25, 0.125)];
disp(ricemath.sht.rotate(c, 1, 0.1, 0.2, 0.3).')
```

Output:

```text
   1.0000 +      0i   0.5675 +      0i   0.2036 + 0.0253i
```

**Method:** The wrapper calls the C export `rm_sht_rotate` and does no arithmetic of its own.

### `rotate_u`

**In plain words:** Rotates coefficients in place and writes complex variances and covariances.

**Call:** `[coefficients, uncertainty] = ricemath.sht.rotate_u(coefficients, std_dev, top, alpha, beta, gamma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `std_dev` | real vector (may be empty) | sample units | Standard uncertainty of each input sample (a scalar applies to all). | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |
| `alpha` | real scalar | radians | First Euler angle. | any finite value |
| `beta` | real scalar | radians | Second Euler angle. | any finite value |
| `gamma` | real scalar | radians | Third Euler angle. | any finite value |

**Result:** `coefficients`: complex column vector; `uncertainty`: n-by-3 array of variance of re, variance of im and covariance.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
c = [1; 0.5; complex(0.25, 0.125)];
[r, u] = ricemath.sht.rotate_u(c, 0.01, 1, 0.1, 0.2, 0.3);
disp(u)
```

Output:

```text
   1.0000e-04            0            0
   1.0395e-04            0            0
   9.8046e-05   9.9980e-05   1.9603e-07
```

**Method:** The wrapper calls the C export `rm_sht_rotate_u` and does no arithmetic of its own.

### `spin_analysis`

**In plain words:** Writes signed-order coefficients from an equal-area complex map.

**Call:** `coefficients = ricemath.sht.spin_analysis(spin, map, n_side, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer scalar | count | Spin weight of the field. | whole number |
| `map` | complex vector (may be empty) | sample units | Map samples, ring first and then longitude. | may be empty |
| `n_side` | nonnegative integer scalar | count | Resolution of the equal-area grid. | 0 or more |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |

**Result:** `coefficients`: complex column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
k = (1:12)'; sm = complex(k / 10, (k - 6) / 20);
disp(ricemath.sht.spin_analysis(1, sm, 1, 1).')
```

Output:

```text
  -0.0468 + 0.2215i        0 +      0i   2.3430 + 0.0901i   0.1491 - 0.1703i
```

**Method:** The wrapper calls the C export `rm_sht_spin_analysis` and does no arithmetic of its own.

### `spin_analysis_refined`

**In plain words:** Writes coefficients with the stated number of residual corrections. It uses residual,

**Call:** `[coefficients, residual, delta] = ricemath.sht.spin_analysis_refined(spin, map, n_side, top, iterations)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer scalar | count | Spin weight of the field. | whole number |
| `map` | complex vector (may be empty) | sample units | Map samples, ring first and then longitude. | may be empty |
| `n_side` | nonnegative integer scalar | count | Resolution of the equal-area grid. | 0 or more |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |
| `iterations` | nonnegative integer scalar | count | Number of residual corrections. | 0 or more |

**Result:** `coefficients`: complex column vector; `residual`: complex column vector; `delta`: complex column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
k = (1:12)'; sm = complex(k / 10, (k - 6) / 20);
[a, r, d] = ricemath.sht.spin_analysis_refined(1, sm, 1, 1, 1);
disp(a.')
```

Output:

```text
  -0.0481 + 0.2276i        0 +      0i   2.2128 + 0.0851i   0.1533 - 0.1750i
```

**Method:** The wrapper calls the C export `rm_sht_spin_analysis_refined` and does no arithmetic of its own.

### `spin_analysis_u`

**In plain words:** Writes coefficients with exact variances and covariances.

**Call:** `[coefficients, variance] = ricemath.sht.spin_analysis_u(spin, map, std_dev, n_side, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer scalar | count | Spin weight of the field. | whole number |
| `map` | complex vector (may be empty) | sample units | Map samples, ring first and then longitude. | may be empty |
| `std_dev` | real vector (may be empty) | sample units | Standard uncertainty of each input sample (a scalar applies to all). | may be empty |
| `n_side` | nonnegative integer scalar | count | Resolution of the equal-area grid. | 0 or more |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |

**Result:** `coefficients`: complex column vector; `variance`: n-by-3 array of variance of re, variance of im and covariance.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
k = (1:12)'; sm = complex(k / 10, (k - 6) / 20);
[a, v] = ricemath.sht.spin_analysis_u(1, sm, 0.01, 1, 1);
disp(v)
```

Output:

```text
   1.0181e-04   1.0181e-04            0
            0            0            0
   1.1054e-04   1.1054e-04            0
   1.0181e-04   1.0181e-04            0
```

**Method:** The wrapper calls the C export `rm_sht_spin_analysis_u` and does no arithmetic of its own.

### `spin_coefficient_index`

**In plain words:** Returns the signed-order harmonic index for degree l and order m.

**Call:** `out = ricemath.sht.spin_coefficient_index(top, l, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | nonnegative integer array | count | Highest degree. | 0 or more |
| `l` | nonnegative integer array | count | Degree of the harmonic, or the matrix size parameter. | 0 or more |
| `m` | integer array | count | Order of the harmonic. | whole number |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.spin_coefficient_index(2, 1, -1))
```

Output:

```text
1
```

**Method:** The wrapper calls the C export `rm_sht_spin_coefficient_index` and does no arithmetic of its own.

### `spin_column`

**In plain words:** Writes a spin-weighted column without the longitude factor. Theta is in radians.

**Call:** `out = ricemath.sht.spin_column(spin, m, theta, len)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer scalar | count | Spin weight of the field. | whole number |
| `m` | integer scalar | count | Order of the harmonic. | whole number |
| `theta` | real scalar | radians | Colatitude. | any finite value |
| `len` | nonnegative integer scalar | count | Number of values to write. | 0 or more |

**Result:** `out`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.spin_column(1, 1, 0.5, 3).')
```

Output:

```text
  -0.029907  -0.106375  -0.220743
```

**Method:** The wrapper calls the C export `rm_sht_spin_column` and does no arithmetic of its own.

### `spin_scratch_len`

**In plain words:** Returns 5 * top + 3 scratch elements. Overflow returns status 3.

**Call:** `out = ricemath.sht.spin_scratch_len(top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | nonnegative integer array | count | Highest degree. | 0 or more |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.spin_scratch_len(4))
```

Output:

```text
23
```

**Method:** The wrapper calls the C export `rm_sht_spin_scratch_len` and does no arithmetic of its own.

### `spin_synthesis`

**In plain words:** Writes the complex map on equal-area rings.

**Call:** `map = ricemath.sht.spin_synthesis(spin, coefficients, top, n_side)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer scalar | count | Spin weight of the field. | whole number |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |
| `n_side` | nonnegative integer scalar | count | Resolution of the equal-area grid. | 0 or more |

**Result:** `map`: complex column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
s = complex([1; 0.25; 0.5; -1], [0.5; -0.125; 0.25; 0.75]);
m = ricemath.sht.spin_synthesis(1, s, 1, 1);
disp(m(1:3).')
```

Output:

```text
  -0.2023 + 0.2227i   0.2583 + 0.5970i   0.4599 - 0.0940i
```

**Method:** The wrapper calls the C export `rm_sht_spin_synthesis` and does no arithmetic of its own.

### `spin_synthesis_u`

**In plain words:** Writes the complex map with exact variances and covariances.

**Call:** `[map, variance] = ricemath.sht.spin_synthesis_u(spin, coefficients, std_dev, top, n_side)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer scalar | count | Spin weight of the field. | whole number |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `std_dev` | real vector (may be empty) | sample units | Standard uncertainty of each input sample (a scalar applies to all). | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |
| `n_side` | nonnegative integer scalar | count | Resolution of the equal-area grid. | 0 or more |

**Result:** `map`: complex column vector; `variance`: n-by-3 array of variance of re, variance of im and covariance.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
s = complex([1; 0.25; 0.5; -1], [0.5; -0.125; 0.25; 0.75]);
[m, v] = ricemath.sht.spin_synthesis_u(1, s, 0.01, 1, 1);
disp(v(1:2, :))
```

Output:

```text
   2.3873e-05   2.3873e-05            0
   2.3873e-05   2.3873e-05            0
```

**Method:** The wrapper calls the C export `rm_sht_spin_synthesis_u` and does no arithmetic of its own.

### `spin_value`

**In plain words:** Returns one spin-weighted value without the longitude factor. Theta is in radians.

**Call:** `out = ricemath.sht.spin_value(spin, m, degree, theta)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer array | count | Spin weight of the field. | whole number |
| `m` | integer array | count | Order of the harmonic. | whole number |
| `degree` | nonnegative integer array | count | Degree of the harmonic. | 0 or more |
| `theta` | real array | radians | Colatitude. | any finite value |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.spin_value(1, 1, 2, 0.5))
```

Output:

```text
-0.1064
```

**Method:** The wrapper calls the C export `rm_sht_spin_value` and does no arithmetic of its own.

### `synthesis`

**In plain words:** Writes a real map, ring first and then longitude.

**Call:** `map = ricemath.sht.synthesis(coefficients, top, grid_kind, grid_count, grid_longitudes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |
| `grid_kind` | integer scalar | count | Grid family: 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy. | whole number |
| `grid_count` | nonnegative integer scalar | count | Number of rings. | 0 or more |
| `grid_longitudes` | nonnegative integer scalar | count | Samples on each ring. | 0 or more |

**Result:** `map`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
c = [1; 0.5; complex(0.25, 0.125)];
m = ricemath.sht.synthesis(c, 1, 0, 2, 3);
disp(m')
```

Output:

```text
   2.8209e-01   5.5474e-01   4.3259e-01   4.8572e-17   2.7265e-01   1.5050e-01
```

**Method:** The wrapper calls the C export `rm_sht_synthesis` and does no arithmetic of its own.

### `synthesis_at`

**In plain words:** Returns one real map sample. Longitude is in radians. Cosine is dimensionless.

**Call:** `out = ricemath.sht.synthesis_at(coefficients, top, longitude, cosine)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |
| `longitude` | real scalar | radians | Longitude. | any finite value |
| `cosine` | real scalar | dimensionless | Cosine of the colatitude. | any finite value |

**Result:** `out`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
c = [1; 0.5; complex(0.25, 0.125)];
disp(ricemath.sht.synthesis_at(c, 1, 0.3, 0.5))
```

Output:

```text
0.2834
```

**Method:** The wrapper calls the C export `rm_sht_synthesis_at` and does no arithmetic of its own.

### `synthesis_u`

**In plain words:** Writes synthesis values and their standard uncertainties.

**Call:** `[map, uncertainty] = ricemath.sht.synthesis_u(coefficients, std_dev, top, grid_kind, grid_count, grid_longitudes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | complex vector (may be empty) | sample units | Harmonic coefficients. | may be empty |
| `std_dev` | real vector (may be empty) | sample units | Standard uncertainty of each input sample (a scalar applies to all). | may be empty |
| `top` | nonnegative integer scalar | count | Highest degree. | 0 or more |
| `grid_kind` | integer scalar | count | Grid family: 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy. | whole number |
| `grid_count` | nonnegative integer scalar | count | Number of rings. | 0 or more |
| `grid_longitudes` | nonnegative integer scalar | count | Samples on each ring. | 0 or more |

**Result:** `map`: column vector; `uncertainty`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
c = [1; 0.5; complex(0.25, 0.125)];
[m, u] = ricemath.sht.synthesis_u(c, 0.01, 1, 0, 2, 3);
disp(u')
```

Output:

```text
   6.9099e-03   6.9099e-03   6.9099e-03   6.9099e-03   6.9099e-03   6.9099e-03
```

**Method:** The wrapper calls the C export `rm_sht_synthesis_u` and does no arithmetic of its own.

### `version`

**In plain words:** Returns the version text of the ricemath.sht library.

**Call:** `out = ricemath.sht.version()`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| none | | | The function has no input. | |

**Result:** `out`: character vector, the package version of Cargo.toml.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.version())
```

Output:

```text
0.1.0
```

**Method:** The wrapper calls the C export `rm_sht_version` and does no arithmetic of its own.

### `vertical_curl`

**In plain words:** Writes the coefficients of the vertical curl of a wind map.

**Call:** `out = ricemath.sht.vertical_curl(north, east, n_side, top, radius, iterations)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | real vector (may be empty) | sample units | See the C export. | finite |
| `east` | real vector (may be empty) | sample units | See the C export. | finite |
| `n_side` | nonnegative integer scalar | count | See the C export. | whole number |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |
| `iterations` | nonnegative integer scalar | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_vertical_curl` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `wigner_3j`

**In plain words:** Returns one Wigner 3j symbol. A forbidden combination gives 0.

**Call:** `out = ricemath.sht.wigner_3j(j1, j2, j3, m1, m2, m3)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | nonnegative integer scalar | count | See the C export. | whole number |
| `j2` | nonnegative integer scalar | count | See the C export. | whole number |
| `j3` | nonnegative integer scalar | count | See the C export. | whole number |
| `m1` | integer scalar (may be negative) | count | See the C export. | whole number |
| `m2` | integer scalar (may be negative) | count | See the C export. | whole number |
| `m3` | integer scalar (may be negative) | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_wigner_3j` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `wigner_3j_all`

**In plain words:** Writes the symbols for every j3. `first` receives the smallest j3.

**Call:** `[out, first] = ricemath.sht.wigner_3j_all(j1, j2, m1, m2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | nonnegative integer scalar | count | See the C export. | whole number |
| `j2` | nonnegative integer scalar | count | See the C export. | whole number |
| `m1` | integer scalar (may be negative) | count | See the C export. | whole number |
| `m2` | integer scalar (may be negative) | count | See the C export. | whole number |

**Result:** `out`, `first`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_wigner_3j_all` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `wigner_3j_range`

**In plain words:** Returns the smallest j3 and the count of j3 values. `out` has 2 elements.

**Call:** `out = ricemath.sht.wigner_3j_range(j1, j2, m1, m2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | nonnegative integer scalar | count | See the C export. | whole number |
| `j2` | nonnegative integer scalar | count | See the C export. | whole number |
| `m1` | integer scalar (may be negative) | count | See the C export. | whole number |
| `m2` | integer scalar (may be negative) | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_wigner_3j_range` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `wigner_d`

**In plain words:** Writes the (2l+1) squared Wigner matrix, row first. Beta is in radians.

**Call:** `out = ricemath.sht.wigner_d(l, beta)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | nonnegative integer scalar | count | Degree of the harmonic, or the matrix size parameter. | 0 or more |
| `beta` | real scalar | radians | Second Euler angle. | any finite value |

**Result:** `out`: column vector.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
d = ricemath.sht.wigner_d(1, 0.5);
disp(reshape(d, 3, 3)')
```

Output:

```text
   0.938791   0.339005   0.061209
  -0.339005   0.877583   0.339005
   0.061209  -0.339005   0.938791
```

**Method:** The wrapper calls the C export `rm_sht_wigner_d` and does no arithmetic of its own.

### `apodised_cap`

**In plain words:** Returns the value of the apodised cap mask at the colatitude theta: 1 inside the cap, 0 outside, and a smooth fall in the edge band.

**Call:** `out = ricemath.sht.apodised_cap(theta, radius, width)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `theta` | real array | radians | Colatitude of the point. | any finite value |
| `radius` | real array | radians | Angular radius of the flat part of the cap. | 0 or more |
| `width` | real array | radians | Width of the smooth edge. | 0 or more |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.apodised_cap(0.1, 0.5, 0.2))
disp(ricemath.sht.apodised_cap(1.0, 0.5, 0.2))
```

Output:

```text
1
0
```

**Method:** The wrapper calls the C export `rm_sht_apodised_cap` and does no arithmetic of its own.

### `apodised_cap_spectrum`

**In plain words:** Writes the power spectrum of an apodised cap mask.

**Call:** `out = ricemath.sht.apodised_cap_spectrum(radius, width, top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `radius` | real scalar | sample units | See the C export. | finite |
| `width` | real scalar | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_apodised_cap_spectrum` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `apodised_cap_work_len`

**In plain words:** Returns the length of the work buffer that the apodised cap spectrum needs, in complex elements.

**Call:** `out = ricemath.sht.apodised_cap_work_len(top)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | nonnegative integer array | count | Highest degree. | 0 or more |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.apodised_cap_work_len(4))
```

Output:

```text
90
```

**Method:** The wrapper calls the C export `rm_sht_apodised_cap_work_len` and does no arithmetic of its own.

### `decouple`

**In plain words:** Solves the binned coupling matrix for the sky spectrum. A matrix that cannot be solved gives an input error naming `k`.

**Call:** `out = ricemath.sht.decouple(k, n, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | real vector (may be empty) | sample units | See the C export. | finite |
| `n` | nonnegative integer scalar | count | See the C export. | whole number |
| `c` | real vector (may be empty) | sample units | See the C export. | finite |

**Result:** `out`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_decouple` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `decouple_u`

**In plain words:** Like rm_sht_decouple, with the exact standard deviation of the result.

**Call:** `[out, uncertainty] = ricemath.sht.decouple_u(k, n, c, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | real vector (may be empty) | sample units | See the C export. | finite |
| `n` | nonnegative integer scalar | count | See the C export. | whole number |
| `c` | real vector (may be empty) | sample units | See the C export. | finite |
| `std_dev` | real vector (may be empty) | sample units | See the C export. | finite |

**Result:** `out`, `uncertainty`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_decouple_u` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `decouple_work_len`

**In plain words:** Returns the length of the work buffer of the mask decoupling, in real elements.

**Call:** `out = ricemath.sht.decouple_work_len(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | nonnegative integer array | count | Number of spectrum bins. | 0 or more |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.decouple_work_len(5))
```

Output:

```text
50
```

**Method:** The wrapper calls the C export `rm_sht_decouple_work_len` and does no arithmetic of its own.

### `vector_analysis`

**In plain words:** Writes gradient and curl coefficients from a wind map. `iterations` sets the refinement count.

**Call:** `[gradient, curl] = ricemath.sht.vector_analysis(north, east, n_side, top, radius, iterations)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | real vector (may be empty) | sample units | See the C export. | finite |
| `east` | real vector (may be empty) | sample units | See the C export. | finite |
| `n_side` | nonnegative integer scalar | count | See the C export. | whole number |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |
| `iterations` | nonnegative integer scalar | count | See the C export. | whole number |

**Result:** `gradient`, `curl`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_vector_analysis` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `vector_synthesis`

**In plain words:** Writes the north and east parts of a wind map from gradient and curl coefficients. Units follow `radius`.

**Call:** `[north, east] = ricemath.sht.vector_synthesis(gradient, curl, top, radius, n_side)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gradient` | complex vector (may be empty) | sample units | See the C export. | finite |
| `curl` | complex vector (may be empty) | sample units | See the C export. | finite |
| `top` | nonnegative integer scalar | count | See the C export. | whole number |
| `radius` | real scalar | sample units | See the C export. | finite |
| `n_side` | nonnegative integer scalar | count | See the C export. | whole number |

**Result:** `north`, `east`: column vectors (a complex vector, an n-by-3 array or a vector of counts where the C buffer has that type).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:length` | A buffer or an input has the wrong length. | Give the length that the detail text names. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Method:** The wrapper calls the C export `rm_sht_vector_synthesis` and does no arithmetic of its own. The reference values of the tests are in `tests/fixtures/`.

### `vector_work_len`

**In plain words:** Returns the complex work length of the vector functions.

**Call:** `out = ricemath.sht.vector_work_len(top, n_side)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | nonnegative integer array | count | Highest degree. | 0 or more |
| `n_side` | nonnegative integer array | count | Grid size parameter. | 0 or more |

**Result:** `out`: array of the input size.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:sht:invalid` | An input is out of range. | Read the detail text and change that input. |
| `ricemath:sht:overflow` | A size is too large. | Use smaller sizes. |

**Example:**

```matlab
disp(ricemath.sht.vector_work_len(3, 2))
```

Output:

```text
128
```

**Method:** The wrapper calls the C export `rm_sht_vector_work_len` and does no arithmetic of its own.

### Functions that MATLAB and Octave do not offer

These functions of the C library have no MATLAB or Octave wrapper. Each one takes or gives a
buffer of a kind that the array wrappers do not bind: a complex or real slice that sets
the size of the result, or a signed integer order (m1, m2, m3). Call them from the C, Python
or Rust library.

- Vector harmonics and gradient: `vector_synthesis`, `gradient_field`, `vector_analysis`,
  `divergence`, `vertical_curl`, `laplacian`, `inverse_laplacian`, `gaussian_smooth`,
  `laplacian_u`, `inverse_laplacian_u`, `gaussian_smooth_u`.
- Wigner 3j and Gaunt: `wigner_3j`, `wigner_3j_range`, `wigner_3j_all`, `clebsch_gordan`, `gaunt`.
- Masked sky: `mask_coupling`, `bin_matrix`, `bin_spectrum`, `decouple`, `decouple_u`,
  `apodised_cap_spectrum`.

## Errors

Without a second output, an error throws an exception with the identifier `ricemath:sht:<kind>` and the C detail text as message. The kinds are `invalid` (status 1), `length` (2), `overflow` (3), `null` (4) and `internal` (5). With a second output, the call does not throw. The first output is `[]` and the second is a structure with the fields `status`, `kind_name`, `message`, and the fields `argument` and `reason` when the detail has them. The wrappers have one output each. For the two-output form, call the helper `ricemath_sht_call(name, args...)`, as the Quick start does.

## Number types

Give real arrays of class `double` or `single`. A scalar applies to all elements of the other inputs. Complex inputs are real and imaginary parts. A `single` input calls the single-precision C export. The result is `single`. Integer arguments must be whole numbers in the range of the C type.

## Accuracy

Every result has the same bits as the Rust core. The tests replay the fixtures of the repository and compare the bits of each result, each status and each detail field. The wrapper does no arithmetic. The printed values in this document have 4 to 6 digits only for display.

## Release notes

- 0.1.0: first version. All functions of the C library, the two output forms, the Octave package and this page.

## Help

Type `help ricemath.sht.<name>` for the text of a function. For other languages, see the [README](../README.md).

## Technical notes

- **Lint:** `mh_style`, `mh_lint` and `mh_metric --ci` check the folder `matlab/`. The C gateway `matlab/src/mex_core.c` is checked with `gcc` warnings, `clang-tidy` and `cppcheck`. A lint exception is a comment `% mh:ignore_style -- <reason>` or `pragma Justify` with a reason.
- **Generated files:** `python3 -I tools/matlab/gen_mex.py --check` checks that `matlab/generated/` matches the C header. `--list` prints the bound functions.
- **Tests:** `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m`. The tests replay the fixture results of the Rust core bit for bit. `test_docs.m` keeps this page equal to the example. `test_pkg.m` builds and installs the package in a temporary folder.
- **Bits:** a result is the C result without change. A `NaN` or an infinity is not an input.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
