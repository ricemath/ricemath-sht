# Excel XLL add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

The XLL add-in gives the `ricemath-sht` functions to Excel for Windows as worksheet functions.
With them you turn a map on a sphere into wave-pattern coefficients and back,
rotate a sky, find the power of each pattern size and carry the uncertainty through each step.
See [functions.md](pages/functions.md) for plain-word guides of each operation.

Status: it runs in 64-bit Excel for Windows only. The XLL is not signed and not published.

## Which route

- Use the Office.js add-in ([excel.md](excel.md)) on the web, on Mac and on Windows.
- Use the XLL on Windows desktop only. It has no web server and it is faster on large sheets.
- Both give the same names `SHT.<ID>`. Load only one of them at a time.

## Install

These are owner steps. The gate does not run them.
The XLL is never signed (owner decision D55). Windows or Excel can mark a downloaded file as blocked.

1. Build the file: `target/xll/ricemath_sht.xll` (see Build).
2. Copy the file to a trusted folder.
3. Right-click the file and choose Properties. Tick Unblock and choose OK.
4. In Excel choose File > Options > Add-ins. In Manage choose Excel Add-ins and Go. Choose Browse and choose the file.
5. Windows SmartScreen or Excel can show a warning about an unsigned add-in. Choose to keep the file only when you built it yourself.

The build has no signing step and no certificate placeholder.

## Quick start

Type these formulas in a cell. Each cell shows the value that follows the arrow.
The first result is `0.188169340375`, and the last formula gives the error `#NUM!`.

<!-- expected output of the XLL harness example -->
```text
SHT.LEGENDRE_VALUE(2, 4, 0.5) = 0.188169340375
SHT.SPIN_VALUE(2, 1, 3, 0.8) = -0.19834764899
SHT.EQUAL_AREA_PIXELS(2) = 48
SHT.LEGENDRE_VALUE(5, 2, 0.5) = #NUM!
```

The harness `excel-xll/tests/harness.c` calls the exported functions and compares these lines with this block.
A change of one line makes the harness fail and print the line.

## Functions

All functions have the prefix `SHT.`. The functions use double precision only.
A function that gives a list returns an array that spills over the cells.
Enum numbers: a ring kind is 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy.
Angles are in radian. Each whole-number argument must be below 2^53.

| Excel name | C function | Arguments |
| --- | --- | --- |
| `SHT.LEGENDRE_COLUMN` | `rm_sht_legendre_column` | m, cosine, count |
| `SHT.LEGENDRE_VALUE` | `rm_sht_legendre_value` | m, degree, x |
| `SHT.GAUSS_LEGENDRE_RINGS` | `rm_sht_gauss_legendre_rings` | count |
| `SHT.POLAR` | `rm_sht_polar` | value, variance |
| `SHT.WIGNER_D` | `rm_sht_wigner_d` | l, beta, out |
| `SHT.ROTATE` | `rm_sht_rotate` | coefficients, top, alpha, beta, gamma, scratch |
| `SHT.ROTATE_U` | `rm_sht_rotate_u` | coefficients, std_dev, top, alpha, beta, gamma, uncertainty, scratch |
| `SHT.POWER_SPECTRUM` | `rm_sht_power_spectrum` | coefficients, top, out |
| `SHT.POWER_SPECTRUM_U` | `rm_sht_power_spectrum_u` | coefficients, std_dev, top, out, uncertainty, noise_bias |
| `SHT.SPIN_COLUMN` | `rm_sht_spin_column` | spin, m, theta, out |
| `SHT.SPIN_VALUE` | `rm_sht_spin_value` | spin, m, degree, theta |
| `SHT.EQUAL_AREA_RINGS` | `rm_sht_equal_area_rings` | n_side, out |
| `SHT.SPIN_SCRATCH_LEN` | `rm_sht_spin_scratch_len` | top |
| `SHT.EQUAL_AREA_PIXELS` | `rm_sht_equal_area_pixels` | n_side |
| `SHT.SPIN_COEFFICIENT_INDEX` | `rm_sht_spin_coefficient_index` | top, l, m |
| `SHT.SPIN_SYNTHESIS` | `rm_sht_spin_synthesis` | spin, coefficients, top, n_side, map, scratch |
| `SHT.SPIN_ANALYSIS` | `rm_sht_spin_analysis` | spin, map, n_side, top, coefficients, scratch |
| `SHT.SPIN_ANALYSIS_REFINED` | `rm_sht_spin_analysis_refined` | spin, map, n_side, top, iterations, coefficients, buffers |
| `SHT.SPIN_SYNTHESIS_U` | `rm_sht_spin_synthesis_u` | spin, coefficients, std_dev, top, n_side, map, variance, scratch |
| `SHT.SPIN_ANALYSIS_U` | `rm_sht_spin_analysis_u` | spin, map, std_dev, n_side, top, coefficients, variance, scratch |
| `SHT.RING_WEIGHTS` | `rm_sht_ring_weights` | rings, cosines, weights |
| `SHT.GRID_SCRATCH_LEN` | `rm_sht_grid_scratch_len` | grid, top |
| `SHT.COEFFICIENT_INDEX` | `rm_sht_coefficient_index` | top, l, m |
| `SHT.SYNTHESIS_AT` | `rm_sht_synthesis_at` | coefficients, top, longitude, cosine |
| `SHT.SYNTHESIS` | `rm_sht_synthesis` | coefficients, top, grid, map, scratch |
| `SHT.ANALYSIS` | `rm_sht_analysis` | map, grid, top, coefficients, scratch |
| `SHT.SYNTHESIS_U` | `rm_sht_synthesis_u` | coefficients, std_dev, top, grid, map, uncertainty, scratch |
| `SHT.ANALYSIS_U` | `rm_sht_analysis_u` | map, std_dev, grid, top, coefficients, variance, scratch |
| `SHT.WIGNER_3J` | `rm_sht_wigner_3j` | j1, j2, j3, m1, m2, m3 |
| `SHT.WIGNER_3J_RANGE` | `rm_sht_wigner_3j_range` | j1, j2, m1, m2 |
| `SHT.WIGNER_3J_ALL` | `rm_sht_wigner_3j_all` | j1, j2, m1, m2 |
| `SHT.CLEBSCH_GORDAN` | `rm_sht_clebsch_gordan` | j1, m1, j2, m2, j, m |
| `SHT.GAUNT` | `rm_sht_gaunt` | l1, l2, l3, m1, m2, m3 |
| `SHT.MASK_COUPLING` | `rm_sht_mask_coupling` | w, top |
| `SHT.BIN_MATRIX` | `rm_sht_bin_matrix` | m, top, edges |
| `SHT.BIN_SPECTRUM` | `rm_sht_bin_spectrum` | c, edges |
| `SHT.DECOUPLE` | `rm_sht_decouple` | k, n, c |
| `SHT.DECOUPLE_U` | `rm_sht_decouple_u` | k, n, c, std_dev |
| `SHT.APODISED_CAP` | `rm_sht_apodised_cap` | theta, radius, width |
| `SHT.APODISED_CAP_SPECTRUM` | `rm_sht_apodised_cap_spectrum` | radius, width, top |
| `SHT.GRADIENT_FIELD` | `rm_sht_gradient_field` | coefficients, top, radius, n_side |
| `SHT.VECTOR_SYNTHESIS` | `rm_sht_vector_synthesis` | gradient, curl, top, radius, n_side |
| `SHT.VECTOR_ANALYSIS` | `rm_sht_vector_analysis` | north, east, n_side, top, radius, iterations |
| `SHT.DIVERGENCE` | `rm_sht_divergence` | north, east, n_side, top, radius, iterations |
| `SHT.VERTICAL_CURL` | `rm_sht_vertical_curl` | north, east, n_side, top, radius, iterations |
| `SHT.LAPLACIAN` | `rm_sht_laplacian` | coefficients, top, radius |
| `SHT.INVERSE_LAPLACIAN` | `rm_sht_inverse_laplacian` | coefficients, top, radius |
| `SHT.GAUSSIAN_SMOOTH` | `rm_sht_gaussian_smooth` | coefficients, top, radius, sigma |
| `SHT.LAPLACIAN_U` | `rm_sht_laplacian_u` | coefficients, std_dev, top, radius, uncertainty |
| `SHT.INVERSE_LAPLACIAN_U` | `rm_sht_inverse_laplacian_u` | coefficients, std_dev, top, radius, uncertainty |
| `SHT.GAUSSIAN_SMOOTH_U` | `rm_sht_gaussian_smooth_u` | coefficients, std_dev, top, radius, sigma, uncertainty |

### `SHT.LEGENDRE_COLUMN`

**In plain words:** Normalised associated Legendre functions of order m, degrees m to m+count-1, as a column; unitless.

**Call:** `=SHT.LEGENDRE_COLUMN(m, cosine, count)`, the C function `rm_sht_legendre_column`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none | Order | a whole number from 0 to 16384 |
| `cosine` | number | none | Cosine of the colatitude | a number from -1 to 1 |
| `count` | number | none | Number of degrees | a whole number from 1 to 16385 - m |

**Result:** a column.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.LEGENDRE_COLUMN(1, 0.3, 5)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_legendre_column` with the same numbers, and returns its result without change.

### `SHT.LEGENDRE_VALUE`

**In plain words:** One normalised associated Legendre function; x is the cosine of the colatitude; unitless.

**Call:** `=SHT.LEGENDRE_VALUE(m, degree, x)`, the C function `rm_sht_legendre_value`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none | Order | a whole number from 0 to 16384 |
| `degree` | number | none | Degree | a whole number from m to 16384 |
| `x` | number | none | Cosine of the colatitude | a number from -1 to 1 |

**Result:** one number.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.LEGENDRE_VALUE(2, 4, 0.5)   ->  0.188169340375
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_legendre_value` with the same numbers, and returns its result without change.

### `SHT.GAUSS_LEGENDRE_RINGS`

**In plain words:** Ring cosines and weights of the Gauss-Legendre grid, two columns; unitless, weights sum to 2.

**Call:** `=SHT.GAUSS_LEGENDRE_RINGS(count)`, the C function `rm_sht_gauss_legendre_rings`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `count` | number | none | Number of rings | a whole number from 1 to 65535 |

**Result:** two columns.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.GAUSS_LEGENDRE_RINGS(5)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_gauss_legendre_rings` with the same numbers, and returns its result without change.

### `SHT.POLAR`

**In plain words:** Amplitude, its std dev (value unit), phase, its std dev (radian); value is re,im; variance is var re,var im,covariance.

**Call:** `=SHT.POLAR(value, variance)`, the C function `rm_sht_polar`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | range or number | none | Range of the real and imaginary parts, in the unit of the value | - |
| `variance` | range or number | none | Range of the variance of re, variance of im and covariance, in unit squared | - |

**Result:** one row of four numbers.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.POLAR(A1:B1, C1:E1)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_polar` with the same numbers, and returns its result without change.

### `SHT.WIGNER_D`

**In plain words:** Wigner small d matrix of degree l, row by row, as a column of out cells; beta in radian; unitless.

**Call:** `=SHT.WIGNER_D(l, beta, out)`, the C function `rm_sht_wigner_d`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | number | none | Degree | a whole number from 0 to 16384 |
| `beta` | number | radian | Rotation angle | a number in radian |
| `out` | number | none | Count or size; see the summary (out) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.WIGNER_D(2, 0.7, 25)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_wigner_d` with the same numbers, and returns its result without change.

### `SHT.ROTATE`

**In plain words:** Rotates coefficients (re,im per row) by the Euler angles in radian; result has re,im columns; scratch is the work length.

**Call:** `=SHT.ROTATE(coefficients, top, alpha, beta, gamma, scratch)`, the C function `rm_sht_rotate`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `alpha` | number | radian | First angle | a number in radian |
| `beta` | number | radian | Second angle | a number in radian |
| `gamma` | number | radian | Third angle | a number in radian |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.ROTATE(A1:B6, 2, 0.3, 0.7, -0.4, 31)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_rotate` with the same numbers, and returns its result without change.

### `SHT.ROTATE_U`

**In plain words:** Rotates coefficients and their std dev; angles in radian; result re,im,var re,var im,covariance; uncertainty must equal the coefficient count.

**Call:** `=SHT.ROTATE_U(coefficients, std_dev, top, alpha, beta, gamma, uncertainty, scratch)`, the C function `rm_sht_rotate_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `std_dev` | range or number | unit of the field | One standard uncertainty, or one for each value, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `alpha` | number | radian | First angle | a number in radian |
| `beta` | number | radian | Second angle | a number in radian |
| `gamma` | number | radian | Third angle | a number in radian |
| `uncertainty` | number | none | Count or size; see the summary (uncertainty) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.ROTATE_U(coefficients, std_dev, top, alpha, beta, gamma, uncertainty, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_rotate_u` with the same numbers, and returns its result without change.

### `SHT.POWER_SPECTRUM`

**In plain words:** Power of each degree 0 to top, as a column of out cells; unit is coefficient unit squared.

**Call:** `=SHT.POWER_SPECTRUM(coefficients, top, out)`, the C function `rm_sht_power_spectrum`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `out` | number | none | Count or size; see the summary (out) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.POWER_SPECTRUM(A1:B6, 2, 3)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_power_spectrum` with the same numbers, and returns its result without change.

### `SHT.POWER_SPECTRUM_U`

**In plain words:** Power, its uncertainty and its noise bias, three columns; the three lengths must be equal.

**Call:** `=SHT.POWER_SPECTRUM_U(coefficients, std_dev, top, out, uncertainty, noise_bias)`, the C function `rm_sht_power_spectrum_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `std_dev` | range or number | unit of the field | One standard uncertainty, or one for each value, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `out` | number | none | Count or size; see the summary (out) | - |
| `uncertainty` | number | none | Count or size; see the summary (uncertainty) | - |
| `noise_bias` | number | none | Count or size; see the summary (noise_bias) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.POWER_SPECTRUM_U(coefficients, std_dev, top, out, uncertainty, noise_bias)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_power_spectrum_u` with the same numbers, and returns its result without change.

### `SHT.SPIN_COLUMN`

**In plain words:** Spin-weighted functions of order m for a colatitude theta in radian, as a column of out cells; unitless.

**Call:** `=SHT.SPIN_COLUMN(spin, m, theta, out)`, the C function `rm_sht_spin_column`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | number | none | Spin weight | a whole number from -16384 to 16384 |
| `m` | number | none | Order | a whole number from -16384 to 16384 |
| `theta` | number | radian | Colatitude | a number from 0 to pi in radian |
| `out` | number | none | Count or size; see the summary (out) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_COLUMN(2, 1, 0.8, 5)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_column` with the same numbers, and returns its result without change.

### `SHT.SPIN_VALUE`

**In plain words:** One spin-weighted function; theta in radian; unitless.

**Call:** `=SHT.SPIN_VALUE(spin, m, degree, theta)`, the C function `rm_sht_spin_value`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | number | none | Spin weight | a whole number from -16384 to 16384 |
| `m` | number | none | Order | a whole number from -16384 to 16384 |
| `degree` | number | none | Degree | a whole number from 0 to 16384 |
| `theta` | number | radian | Colatitude | a number from 0 to pi in radian |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_VALUE(2, 1, 3, 0.8)   ->  -0.19834764899
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_value` with the same numbers, and returns its result without change.

### `SHT.EQUAL_AREA_RINGS`

**In plain words:** Equal-area rings, rows of cosine, pixel count, first longitude in radian; out is 3 times (4 n_side - 1).

**Call:** `=SHT.EQUAL_AREA_RINGS(n_side, out)`, the C function `rm_sht_equal_area_rings`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_side` | number | none | Pixels on a side | a whole number from 1 to 8192 |
| `out` | number | none | Count or size; see the summary (out) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.EQUAL_AREA_RINGS(1, 9)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_equal_area_rings` with the same numbers, and returns its result without change.

### `SHT.SPIN_SCRATCH_LEN`

**In plain words:** Work length of the spin transforms for top; count of numbers.

**Call:** `=SHT.SPIN_SCRATCH_LEN(top)`, the C function `rm_sht_spin_scratch_len`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_SCRATCH_LEN(2)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_scratch_len` with the same numbers, and returns its result without change.

### `SHT.EQUAL_AREA_PIXELS`

**In plain words:** Pixel count of the equal-area grid; count.

**Call:** `=SHT.EQUAL_AREA_PIXELS(n_side)`, the C function `rm_sht_equal_area_pixels`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_side` | number | none | Pixels on a side | a whole number from 1 to 8192 |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.EQUAL_AREA_PIXELS(2)   ->  48
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_equal_area_pixels` with the same numbers, and returns its result without change.

### `SHT.SPIN_COEFFICIENT_INDEX`

**In plain words:** Position of the spin coefficient of degree l and order m; m may be negative; count.

**Call:** `=SHT.SPIN_COEFFICIENT_INDEX(top, l, m)`, the C function `rm_sht_spin_coefficient_index`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `l` | number | none | Degree | a whole number from 0 to top |
| `m` | number | none | Order | a whole number from -l to l |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_COEFFICIENT_INDEX(2, 2, -1)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_coefficient_index` with the same numbers, and returns its result without change.

### `SHT.SPIN_SYNTHESIS`

**In plain words:** Spin synthesis on the equal-area grid; map is the pixel count; result re,im per pixel.

**Call:** `=SHT.SPIN_SYNTHESIS(spin, coefficients, top, n_side, map, scratch)`, the C function `rm_sht_spin_synthesis`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | number | none | Spin weight | a whole number from -16384 to 16384 |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `n_side` | number | none | Pixels on a side | a whole number from 1 to 8192 |
| `map` | number | none | Count or size; see the summary (map) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_SYNTHESIS(spin, coefficients, top, n_side, map, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_synthesis` with the same numbers, and returns its result without change.

### `SHT.SPIN_ANALYSIS`

**In plain words:** Spin analysis of a map (re,im per row); coefficients is the output count; result re,im.

**Call:** `=SHT.SPIN_ANALYSIS(spin, map, n_side, top, coefficients, scratch)`, the C function `rm_sht_spin_analysis`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | number | none | Spin weight | a whole number from -16384 to 16384 |
| `map` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `n_side` | number | none | Pixels on a side | a whole number from 1 to 8192 |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `coefficients` | number | none | Count or size; see the summary (coefficients) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_ANALYSIS(spin, map, n_side, top, coefficients, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_analysis` with the same numbers, and returns its result without change.

### `SHT.SPIN_ANALYSIS_REFINED`

**In plain words:** Refined spin analysis; buffers is the length of each of the three work slices.

**Call:** `=SHT.SPIN_ANALYSIS_REFINED(spin, map, n_side, top, iterations, coefficients, buffers)`, the C function `rm_sht_spin_analysis_refined`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | number | none | Spin weight | a whole number from -16384 to 16384 |
| `map` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `n_side` | number | none | Pixels on a side | a whole number from 1 to 8192 |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `iterations` | number | none | Number of iterations | a whole number from 0 to 1000 |
| `coefficients` | number | none | Count or size; see the summary (coefficients) | - |
| `buffers` | number | none | Count or size; see the summary (buffers) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_ANALYSIS_REFINED(spin, map, n_side, top, iterations, coefficients, buffers)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_analysis_refined` with the same numbers, and returns its result without change.

### `SHT.SPIN_SYNTHESIS_U`

**In plain words:** Spin synthesis with variance; map and variance lengths must be equal; result re,im,var re,var im,covariance.

**Call:** `=SHT.SPIN_SYNTHESIS_U(spin, coefficients, std_dev, top, n_side, map, variance, scratch)`, the C function `rm_sht_spin_synthesis_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | number | none | Spin weight | a whole number from -16384 to 16384 |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `std_dev` | range or number | unit of the field | One standard uncertainty, or one for each value, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `n_side` | number | none | Pixels on a side | a whole number from 1 to 8192 |
| `map` | number | none | Count or size; see the summary (map) | - |
| `variance` | number | none | Count or size; see the summary (variance) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_SYNTHESIS_U(spin, coefficients, std_dev, top, n_side, map, variance, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_synthesis_u` with the same numbers, and returns its result without change.

### `SHT.SPIN_ANALYSIS_U`

**In plain words:** Spin analysis with variance; coefficients and variance lengths must be equal; result re,im,var re,var im,covariance.

**Call:** `=SHT.SPIN_ANALYSIS_U(spin, map, std_dev, n_side, top, coefficients, variance, scratch)`, the C function `rm_sht_spin_analysis_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | number | none | Spin weight | a whole number from -16384 to 16384 |
| `map` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `std_dev` | range or number | unit of the field | One standard uncertainty, or one for each value, in the unit of the field | - |
| `n_side` | number | none | Pixels on a side | a whole number from 1 to 8192 |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `coefficients` | number | none | Count or size; see the summary (coefficients) | - |
| `variance` | number | none | Count or size; see the summary (variance) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SPIN_ANALYSIS_U(spin, map, std_dev, n_side, top, coefficients, variance, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_spin_analysis_u` with the same numbers, and returns its result without change.

### `SHT.RING_WEIGHTS`

**In plain words:** Ring cosines and weights; rings is kind,count,longitudes; kind 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy; lengths must be equal.

**Call:** `=SHT.RING_WEIGHTS(rings, cosines, weights)`, the C function `rm_sht_ring_weights`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rings` | range or number | none | Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy | - |
| `cosines` | number | none | Count or size; see the summary (cosines) | - |
| `weights` | number | none | Count or size; see the summary (weights) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.RING_WEIGHTS(A1:C1, 4, 4)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_ring_weights` with the same numbers, and returns its result without change.

### `SHT.GRID_SCRATCH_LEN`

**In plain words:** Work length of the transforms for a grid (kind,count,longitudes) and top; count of numbers.

**Call:** `=SHT.GRID_SCRATCH_LEN(grid, top)`, the C function `rm_sht_grid_scratch_len`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `grid` | range or number | none | Count or size; see the summary (grid) | - |
| `top` | number | none | Count or size; see the summary (top) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.GRID_SCRATCH_LEN(A1:C1, 2)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_grid_scratch_len` with the same numbers, and returns its result without change.

### `SHT.COEFFICIENT_INDEX`

**In plain words:** Position of the coefficient of degree l and order m; count.

**Call:** `=SHT.COEFFICIENT_INDEX(top, l, m)`, the C function `rm_sht_coefficient_index`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `l` | number | none | Degree | a whole number from 0 to top |
| `m` | number | none | Order | a whole number from 0 to l |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.COEFFICIENT_INDEX(4, 2, 1)   ->  6
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_coefficient_index` with the same numbers, and returns its result without change.

### `SHT.SYNTHESIS_AT`

**In plain words:** Value at one point; longitude in radian; cosine of the colatitude; unit is coefficient unit.

**Call:** `=SHT.SYNTHESIS_AT(coefficients, top, longitude, cosine)`, the C function `rm_sht_synthesis_at`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `longitude` | number | radian | Longitude | a number in radian |
| `cosine` | number | none | Cosine of the colatitude | a number from -1 to 1 |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SYNTHESIS_AT(A1:B6, 2, 0.4, 0.3)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_synthesis_at` with the same numbers, and returns its result without change.

### `SHT.SYNTHESIS`

**In plain words:** Map on a grid (kind,count,longitudes), as a column of map cells; unit is coefficient unit.

**Call:** `=SHT.SYNTHESIS(coefficients, top, grid, map, scratch)`, the C function `rm_sht_synthesis`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `grid` | range or number | none | Count or size; see the summary (grid) | - |
| `map` | number | none | Count or size; see the summary (map) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SYNTHESIS(coefficients, top, grid, map, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_synthesis` with the same numbers, and returns its result without change.

### `SHT.ANALYSIS`

**In plain words:** Coefficients of a map on a grid; coefficients is the output count; result re,im.

**Call:** `=SHT.ANALYSIS(map, grid, top, coefficients, scratch)`, the C function `rm_sht_analysis`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `map` | range or number | unit of the field | Column of the map, ring by ring, in the unit of the field | - |
| `grid` | range or number | none | Count or size; see the summary (grid) | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `coefficients` | number | none | Count or size; see the summary (coefficients) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.ANALYSIS(map, grid, top, coefficients, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_analysis` with the same numbers, and returns its result without change.

### `SHT.SYNTHESIS_U`

**In plain words:** Map and its std dev on a grid; map and uncertainty lengths must be equal; two columns.

**Call:** `=SHT.SYNTHESIS_U(coefficients, std_dev, top, grid, map, uncertainty, scratch)`, the C function `rm_sht_synthesis_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range or number | unit of the field | Range of re and im columns, row by row, in the unit of the field | - |
| `std_dev` | range or number | unit of the field | One standard uncertainty, or one for each value, in the unit of the field | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `grid` | range or number | none | Count or size; see the summary (grid) | - |
| `map` | number | none | Count or size; see the summary (map) | - |
| `uncertainty` | number | none | Count or size; see the summary (uncertainty) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.SYNTHESIS_U(coefficients, std_dev, top, grid, map, uncertainty, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_synthesis_u` with the same numbers, and returns its result without change.

### `SHT.ANALYSIS_U`

**In plain words:** Coefficients and variance of a map; lengths must be equal; result re,im,var re,var im,covariance.

**Call:** `=SHT.ANALYSIS_U(map, std_dev, grid, top, coefficients, variance, scratch)`, the C function `rm_sht_analysis_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `map` | range or number | unit of the field | Column of the map, ring by ring, in the unit of the field | - |
| `std_dev` | range or number | unit of the field | One standard uncertainty, or one for each value, in the unit of the field | - |
| `grid` | range or number | none | Count or size; see the summary (grid) | - |
| `top` | number | none | Highest degree | a whole number from 0 to 16384 |
| `coefficients` | number | none | Count or size; see the summary (coefficients) | - |
| `variance` | number | none | Count or size; see the summary (variance) | - |
| `scratch` | number | none | Count or size; see the summary (scratch) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.ANALYSIS_U(map, std_dev, grid, top, coefficients, variance, scratch)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_analysis_u` with the same numbers, and returns its result without change.

### `SHT.WIGNER_3J`

**In plain words:** Wigner 3j symbol; j are whole numbers, m are whole numbers that may be negative; unitless.

**Call:** `=SHT.WIGNER_3J(j1, j2, j3, m1, m2, m3)`, the C function `rm_sht_wigner_3j`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | number | see the summary | First angular momentum | - |
| `j2` | number | see the summary | Second angular momentum | - |
| `j3` | number | see the summary | Third angular momentum | - |
| `m1` | number | see the summary | First order, a whole number that may be negative | - |
| `m2` | number | see the summary | Second order, a whole number that may be negative | - |
| `m3` | number | see the summary | Third order, a whole number that may be negative | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.WIGNER_3J(j1, j2, j3, m1, m2, m3)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_wigner_3j` with the same numbers, and returns its result without change.

### `SHT.WIGNER_3J_RANGE`

**In plain words:** Smallest j3 and the count of j3 values, one row of two cells; count.

**Call:** `=SHT.WIGNER_3J_RANGE(j1, j2, m1, m2)`, the C function `rm_sht_wigner_3j_range`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | number | see the summary | First angular momentum | - |
| `j2` | number | see the summary | Second angular momentum | - |
| `m1` | number | see the summary | First order, a whole number that may be negative | - |
| `m2` | number | see the summary | Second order, a whole number that may be negative | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.WIGNER_3J_RANGE(j1, j2, m1, m2)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_wigner_3j_range` with the same numbers, and returns its result without change.

### `SHT.WIGNER_3J_ALL`

**In plain words:** Wigner 3j symbols for all j3, rows of j3 and value; unitless.

**Call:** `=SHT.WIGNER_3J_ALL(j1, j2, m1, m2)`, the C function `rm_sht_wigner_3j_all`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | number | see the summary | First angular momentum | - |
| `j2` | number | see the summary | Second angular momentum | - |
| `m1` | number | see the summary | First order, a whole number that may be negative | - |
| `m2` | number | see the summary | Second order, a whole number that may be negative | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.WIGNER_3J_ALL(j1, j2, m1, m2)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_wigner_3j_all` with the same numbers, and returns its result without change.

### `SHT.CLEBSCH_GORDAN`

**In plain words:** Clebsch-Gordan coefficient; unitless.

**Call:** `=SHT.CLEBSCH_GORDAN(j1, m1, j2, m2, j, m)`, the C function `rm_sht_clebsch_gordan`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | number | see the summary | First angular momentum | - |
| `m1` | number | see the summary | First order, a whole number that may be negative | - |
| `j2` | number | see the summary | Second angular momentum | - |
| `m2` | number | see the summary | Second order, a whole number that may be negative | - |
| `j` | number | see the summary | Total angular momentum | - |
| `m` | number | see the summary | Order, a whole number that may be negative | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.CLEBSCH_GORDAN(j1, m1, j2, m2, j, m)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_clebsch_gordan` with the same numbers, and returns its result without change.

### `SHT.GAUNT`

**In plain words:** Gaunt coefficient; unitless.

**Call:** `=SHT.GAUNT(l1, l2, l3, m1, m2, m3)`, the C function `rm_sht_gaunt`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l1` | number | see the summary | First degree | - |
| `l2` | number | see the summary | Second degree | - |
| `l3` | number | see the summary | Third degree | - |
| `m1` | number | see the summary | First order, a whole number that may be negative | - |
| `m2` | number | see the summary | Second order, a whole number that may be negative | - |
| `m3` | number | see the summary | Third order, a whole number that may be negative | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.GAUNT(l1, l2, l3, m1, m2, m3)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_gaunt` with the same numbers, and returns its result without change.

### `SHT.MASK_COUPLING`

**In plain words:** Coupling matrix of a mask power spectrum w (degrees 0 to top), (top+1) by (top+1) cells; unitless.

**Call:** `=SHT.MASK_COUPLING(w, top)`, the C function `rm_sht_mask_coupling`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | range | see the summary | Power spectrum of the mask, degrees 0 to top, one row | - |
| `top` | number | see the summary | Highest degree | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.MASK_COUPLING(w, top)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_mask_coupling` with the same numbers, and returns its result without change.

### `SHT.BIN_MATRIX`

**In plain words:** Bins a (top+1) by (top+1) matrix by the degree edges (a range of whole numbers), as a bins by bins matrix; unitless.

**Call:** `=SHT.BIN_MATRIX(m, top, edges)`, the C function `rm_sht_bin_matrix`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | range | see the summary | Order, a whole number that may be negative | - |
| `top` | number | see the summary | Highest degree | - |
| `edges` | range | see the summary | Bin edges, whole numbers that increase, in a row or column | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.BIN_MATRIX(m, top, edges)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_bin_matrix` with the same numbers, and returns its result without change.

### `SHT.BIN_SPECTRUM`

**In plain words:** Mean of a spectrum in each bin of the degree edges, as a column; unit is spectrum unit.

**Call:** `=SHT.BIN_SPECTRUM(c, edges)`, the C function `rm_sht_bin_spectrum`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range | see the summary | Spectrum values, one range | - |
| `edges` | range | see the summary | Bin edges, whole numbers that increase, in a row or column | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.BIN_SPECTRUM(c, edges)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_bin_spectrum` with the same numbers, and returns its result without change.

### `SHT.DECOUPLE`

**In plain words:** Solves k x = c for a binned spectrum; k has n by n cells, c has n cells; result is a column of n cells.

**Call:** `=SHT.DECOUPLE(k, n, c)`, the C function `rm_sht_decouple`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | range | see the summary | Coupling matrix, n by n cells, row by row | - |
| `n` | number | see the summary | Matrix size | - |
| `c` | range | see the summary | Spectrum values, one range | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.DECOUPLE(k, n, c)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_decouple` with the same numbers, and returns its result without change.

### `SHT.DECOUPLE_U`

**In plain words:** Solves k x = c and gives the std dev of x from the std dev of c; two columns, value and std dev.

**Call:** `=SHT.DECOUPLE_U(k, n, c, std_dev)`, the C function `rm_sht_decouple_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | range | see the summary | Coupling matrix, n by n cells, row by row | - |
| `n` | number | see the summary | Matrix size | - |
| `c` | range | see the summary | Spectrum values, one range | - |
| `std_dev` | range | see the summary | Standard deviation of each input: one value, or two for each coefficient (re, im), or the input count | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.DECOUPLE_U(k, n, c, std_dev)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_decouple_u` with the same numbers, and returns its result without change.

### `SHT.APODISED_CAP`

**In plain words:** Value of an apodised cap mask at the colatitude theta; angles in radian; unitless.

**Call:** `=SHT.APODISED_CAP(theta, radius, width)`, the C function `rm_sht_apodised_cap`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `theta` | number | see the summary | Colatitude in radian | - |
| `radius` | number | see the summary | Radius | - |
| `width` | number | see the summary | Width of the soft edge | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.APODISED_CAP(theta, radius, width)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_apodised_cap` with the same numbers, and returns its result without change.

### `SHT.APODISED_CAP_SPECTRUM`

**In plain words:** Power spectrum of an apodised cap mask, degrees 0 to top, as a column; angles in radian; unitless.

**Call:** `=SHT.APODISED_CAP_SPECTRUM(radius, width, top)`, the C function `rm_sht_apodised_cap_spectrum`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `radius` | number | see the summary | Radius | - |
| `width` | number | see the summary | Width of the soft edge | - |
| `top` | number | see the summary | Highest degree | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.APODISED_CAP_SPECTRUM(radius, width, top)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_apodised_cap_spectrum` with the same numbers, and returns its result without change.

### `SHT.GRADIENT_FIELD`

**In plain words:** Gradient of a scalar map on the equal-area grid; two columns, north and east, one row per pixel.

**Call:** `=SHT.GRADIENT_FIELD(coefficients, top, radius, n_side)`, the C function `rm_sht_gradient_field`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range | see the summary | Range of re and im columns, row by row | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `n_side` | number | see the summary | Grid size; the grid has 12 n_side^2 pixels (at most 73) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.GRADIENT_FIELD(coefficients, top, radius, n_side)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_gradient_field` with the same numbers, and returns its result without change.

### `SHT.VECTOR_SYNTHESIS`

**In plain words:** Wind map from gradient and curl coefficients (re,im per row); two columns, north and east.

**Call:** `=SHT.VECTOR_SYNTHESIS(gradient, curl, top, radius, n_side)`, the C function `rm_sht_vector_synthesis`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gradient` | range | see the summary | Gradient coefficients, re and im, row by row | - |
| `curl` | range | see the summary | Curl coefficients, re and im, row by row | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `n_side` | number | see the summary | Grid size; the grid has 12 n_side^2 pixels (at most 73) | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.VECTOR_SYNTHESIS(gradient, curl, top, radius, n_side)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_vector_synthesis` with the same numbers, and returns its result without change.

### `SHT.VECTOR_ANALYSIS`

**In plain words:** Gradient and curl coefficients of a wind map; four columns, re,im of gradient then re,im of curl.

**Call:** `=SHT.VECTOR_ANALYSIS(north, east, n_side, top, radius, iterations)`, the C function `rm_sht_vector_analysis`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | range | see the summary | North wind of each pixel, one range | - |
| `east` | range | see the summary | East wind of each pixel, one range | - |
| `n_side` | number | see the summary | Grid size; the grid has 12 n_side^2 pixels (at most 73) | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `iterations` | number | see the summary | Count of refinement steps | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.VECTOR_ANALYSIS(north, east, n_side, top, radius, iterations)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_vector_analysis` with the same numbers, and returns its result without change.

### `SHT.DIVERGENCE`

**In plain words:** Coefficients of the divergence of a wind map; result re,im per row.

**Call:** `=SHT.DIVERGENCE(north, east, n_side, top, radius, iterations)`, the C function `rm_sht_divergence`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | range | see the summary | North wind of each pixel, one range | - |
| `east` | range | see the summary | East wind of each pixel, one range | - |
| `n_side` | number | see the summary | Grid size; the grid has 12 n_side^2 pixels (at most 73) | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `iterations` | number | see the summary | Count of refinement steps | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.DIVERGENCE(north, east, n_side, top, radius, iterations)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_divergence` with the same numbers, and returns its result without change.

### `SHT.VERTICAL_CURL`

**In plain words:** Coefficients of the vertical curl of a wind map; result re,im per row.

**Call:** `=SHT.VERTICAL_CURL(north, east, n_side, top, radius, iterations)`, the C function `rm_sht_vertical_curl`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | range | see the summary | North wind of each pixel, one range | - |
| `east` | range | see the summary | East wind of each pixel, one range | - |
| `n_side` | number | see the summary | Grid size; the grid has 12 n_side^2 pixels (at most 73) | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `iterations` | number | see the summary | Count of refinement steps | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.VERTICAL_CURL(north, east, n_side, top, radius, iterations)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_vertical_curl` with the same numbers, and returns its result without change.

### `SHT.LAPLACIAN`

**In plain words:** Laplacian of coefficients (re,im per row); result re,im.

**Call:** `=SHT.LAPLACIAN(coefficients, top, radius)`, the C function `rm_sht_laplacian`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range | see the summary | Range of re and im columns, row by row | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.LAPLACIAN(coefficients, top, radius)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_laplacian` with the same numbers, and returns its result without change.

### `SHT.INVERSE_LAPLACIAN`

**In plain words:** Inverse Laplacian of coefficients; the mean part is zero; result re,im.

**Call:** `=SHT.INVERSE_LAPLACIAN(coefficients, top, radius)`, the C function `rm_sht_inverse_laplacian`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range | see the summary | Range of re and im columns, row by row | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.INVERSE_LAPLACIAN(coefficients, top, radius)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_inverse_laplacian` with the same numbers, and returns its result without change.

### `SHT.GAUSSIAN_SMOOTH`

**In plain words:** Gaussian smoothing of coefficients; sigma is an angle in radian; result re,im.

**Call:** `=SHT.GAUSSIAN_SMOOTH(coefficients, top, radius, sigma)`, the C function `rm_sht_gaussian_smooth`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range | see the summary | Range of re and im columns, row by row | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `sigma` | number | see the summary | Width of the smoothing in radian | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.GAUSSIAN_SMOOTH(coefficients, top, radius, sigma)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_gaussian_smooth` with the same numbers, and returns its result without change.

### `SHT.LAPLACIAN_U`

**In plain words:** Laplacian and its std dev; uncertainty must equal the coefficient count; result re,im,var re,var im,covariance.

**Call:** `=SHT.LAPLACIAN_U(coefficients, std_dev, top, radius, uncertainty)`, the C function `rm_sht_laplacian_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range | see the summary | Range of re and im columns, row by row | - |
| `std_dev` | range | see the summary | Standard deviation of each input: one value, or two for each coefficient (re, im), or the input count | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `uncertainty` | number | see the summary | Count of result rows; must equal the coefficient count | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.LAPLACIAN_U(coefficients, std_dev, top, radius, uncertainty)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_laplacian_u` with the same numbers, and returns its result without change.

### `SHT.INVERSE_LAPLACIAN_U`

**In plain words:** Inverse Laplacian and its std dev; uncertainty must equal the coefficient count; result re,im,var re,var im,covariance.

**Call:** `=SHT.INVERSE_LAPLACIAN_U(coefficients, std_dev, top, radius, uncertainty)`, the C function `rm_sht_inverse_laplacian_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range | see the summary | Range of re and im columns, row by row | - |
| `std_dev` | range | see the summary | Standard deviation of each input: one value, or two for each coefficient (re, im), or the input count | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `uncertainty` | number | see the summary | Count of result rows; must equal the coefficient count | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.INVERSE_LAPLACIAN_U(coefficients, std_dev, top, radius, uncertainty)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_inverse_laplacian_u` with the same numbers, and returns its result without change.

### `SHT.GAUSSIAN_SMOOTH_U`

**In plain words:** Gaussian smoothing and its std dev; uncertainty must equal the coefficient count; result re,im,var re,var im,covariance.

**Call:** `=SHT.GAUSSIAN_SMOOTH_U(coefficients, std_dev, top, radius, sigma, uncertainty)`, the C function `rm_sht_gaussian_smooth_u`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | range | see the summary | Range of re and im columns, row by row | - |
| `std_dev` | range | see the summary | Standard deviation of each input: one value, or two for each coefficient (re, im), or the input count | - |
| `top` | number | see the summary | Highest degree | - |
| `radius` | number | see the summary | Radius | - |
| `sigma` | number | see the summary | Width of the smoothing in radian | - |
| `uncertainty` | number | see the summary | Count of result rows; must equal the coefficient count | - |

**Result:** a number, or an array that spills over the cells below and to the right.

**Errors:**

| Error | Cause | Fix |
| --- | --- | --- |
| `#NUM!` | An argument is invalid or out of its limits, or a whole number is above 2^53 | Use a value inside the limits |
| `#VALUE!` | A range has the wrong length or shape | Give the range the length that the table shows |

**Example:**

```text
=SHT.GAUSSIAN_SMOOTH_U(coefficients, std_dev, top, radius, sigma, uncertainty)
```

**Method:** the XLL checks the arguments, calls the C function `rm_sht_gaussian_smooth_u` with the same numbers, and returns its result without change.

### Functions that are not UDFs

The three work-length functions `rm_sht_decouple_work_len`, `rm_sht_apodised_cap_work_len` and `rm_sht_vector_work_len` have no UDF. The UDFs `SHT.DECOUPLE`, `SHT.APODISED_CAP_SPECTRUM` and the vector UDFs find the work length inside each call.
The new UDFs have no argument for the output length: the UDF finds it. The vector UDFs accept `n_side` up to 73 and a work area up to 16384 complex numbers. The harness test `test_new_coverage` reads the C header and fails when an export has no UDF row and no reason.

## Errors

| Excel error | Meaning |
| --- | --- |
| `#NUM!` | An argument is invalid (out of limits, or a whole number above 2^53). |
| `#VALUE!` | A length does not fit: a range has the wrong size, or a buffer is too short. |

## Number types

Each number is a double-precision number. A whole-number argument must be exact: above 2^53 it gives `#NUM!`.

## Accuracy

The XLL adds no arithmetic. Each result has the same bits as the C function. The harness replays every fixture row and compares the bits.

## Release notes

Nothing is published. There is no release of the XLL.

## Help

Read [c-api.md](c-api.md) for the C functions. Read [excel.md](excel.md) for the Office.js add-in.

## Build

The gate builds the add-in. The output is `target/xll/ricemath_sht.xll`.

1. `cargo build --offline --locked --release --target x86_64-pc-windows-gnu -p ricemath-sht-capi`
2. `x86_64-w64-mingw32-gcc ... -shared -static-libgcc excel-xll/src/xll.c <library> -o target/xll/ricemath_sht.xll`

## Technical notes

**The declarations.** `excel-xll/src/xll_abi.h` holds the declarations of the XLOPER12 types, the type codes and the call-back.
They are own text, written from the public reference. No Microsoft SDK file is in the tree, and none is fetched.
Size checks pin the layout of each declared type.

**Lint and tests.** The gcc flags are `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow` and more (see `tools/gate.sh`).
The gate runs `clang-tidy` (config `excel-xll/.clang-tidy`) and `cppcheck`, and each tool that is missing fails the step.
The harness `excel-xll/tests/harness.c` runs under wine. It plays the part of Excel: it loads the XLL, calls `xlAutoOpen`, and calls each UDF.
The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="`.
The exception syntax for a lint finding in an included `.c` file is a comment `// NOLINT(bugprone-suspicious-include): <reason>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
