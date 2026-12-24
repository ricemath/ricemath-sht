# ricemath-sht for COBOL

Languages: Rust, C, Python, Go, Java, C#, R, Fortran, Ada, Perl, MATLAB, Excel, WebAssembly, COBOL

ricemath-sht does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also gives ring weights, Legendre functions, rotations,
spin transforms, power spectra and uncertainty from your input errors. The library
is written in Rust. This folder lets a COBOL program call it. It needs GnuCOBOL 3 or later (`cobc`).

<!-- user-page -->

## Install

1. Build the C library: `cargo build --release --manifest-path capi/Cargo.toml`. This makes `target/release/libricemath_sht_capi.a`.
2. Compile the entry file: `gcc -c -I capi/include cobol/src/ricemath_sht_cobol.c -o ricemath_sht_cobol.o`.
3. Compile your program with the copybooks and link both:
   `cobc -x -I cobol/copy -o myprog myprog.cob ricemath_sht_cobol.o -Ltarget/release -l:libricemath_sht_capi.a -lm -ldl -lpthread`

The C functions of the library take a struct by value. COBOL cannot pass a struct by value.
So `cobol/src/ricemath_sht_cobol.c` gives each C function one flat entry named `rmc_<name>`
(for the 32-bit float form, `rmc_<name>_f32`). The entry takes the fields as plain arguments and calls the C function.
The file is made from the header `capi/include/ricemath_sht.h` by `cobol/tools/gen_shim.py`.

## Types in COBOL

- `double`: `COMP-2`. `float`: `COMP-1`.
- `size_t`: `BINARY-C-LONG UNSIGNED`. `int32_t`: `BINARY-LONG`.
- Scalars go `BY VALUE`. A complex number is two arguments, `re` and `im`, `BY VALUE`.
  A complex variance is three: `re`, `im`, `cov`. A grid is three: kind, count, longitudes.
- An array goes `BY REFERENCE` (its first item), followed by its item count `BY VALUE`.
  A complex array is a table of `COMP-2` items with `re` and `im` side by side.
- The return value is the status: `CALL "rmc_..." USING ... RETURNING RC` with `RC` as `BINARY-LONG`.
- `cobol/copy/RMSHT-STATUS.cpy` has the status codes. `cobol/copy/RMSHT-GRID.cpy` has the grid kinds.
  `cobol/copy/RMSHT-ENTRIES.cpy` lists all entry names.

## Example

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "RMSHT-STATUS.cpy".
       01 RINGS.
          05 COSINE COMP-2 OCCURS 3.
          05 WEIGHT COMP-2 OCCURS 3.
       01 N BINARY-C-LONG UNSIGNED VALUE 3.
       01 RC BINARY-LONG.
       PROCEDURE DIVISION.
           CALL "rmc_gauss_legendre_rings" USING
              BY REFERENCE COSINE(1) BY VALUE N
              BY REFERENCE WEIGHT(1) BY VALUE N
              RETURNING RC
           IF RC = RM-SHT-OK
              DISPLAY COSINE(1) " " WEIGHT(1)
           END-IF
           STOP RUN.
```

Output: the first cosine, 0.7745966692414834, and its weight, 0.5555555555555556.
The cosines and the weights are two arrays of the same length, so the example uses a group of
six items: the cosines first, then the weights, as the fixtures do.

## Errors

Each call returns a status. 0 means success. Other codes (in `RMSHT-STATUS.cpy`):
1 `RM-SHT-INVALID` (bad input, grid kind or overlap), 2 `RM-SHT-LENGTH` (an array has the wrong length),
3 `RM-SHT-OVERFLOW`, 4 `RM-SHT-NULL`, 5 `RM-SHT-INTERNAL`.
A rejected call leaves your output arrays unchanged and the program goes on. Always test `RC`.

## Uncertainty (std_dev) functions

COBOL has no optional arguments. A function that takes a `std_dev` array has its own entry with `_u` at the end,
for example `rmc_synthesis_u`, as in the Python and WebAssembly packages. The `_u` entries are covered.

## Functions that COBOL cannot call

- The C callback style: the C library has no function that takes a callback, so there is no `PROCEDURE-POINTER` use.
- Vector fields (gradient, divergence, curl, Laplacian, smoothing) and the Wigner 3j, Clebsch-Gordan and Gaunt
  functions are not in the C header, so no COBOL entry exists for them.

## Functions

Inputs and results use the plain words of the Rust library. Names in the text are the Rust names; the COBOL
entry is the name with `rmc_` in front. Slice arguments are an array plus a length.

### rmc_gauss_legendre_rings

Entry arguments, in order: `void *cosines, size_t cosines_len, void *weights, size_t weights_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_gauss_legendre_rings_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives the rings of a grid that is best for adding up a function on a sphere. For each ring it gives the cosine of the colatitude and a weight. You need it when you want the grid of a Gauss–Legendre transform.

**Inputs:** `cosines`: an output slice with one item for each ring, 1 to 65535 items. `weights`: an output slice with the same length. Both can be `f32` or `f64`.

**Result:** The cosines of the colatitudes, from the north pole to the south pole, and the weight of each ring. The weights add up to 2.

**It fails when:** `cosines` is empty or has more than 65535 items. `weights` has another length than `cosines`. Both give a `Length` error.

### rmc_legendre_column

Entry arguments, in order: `size_t m, double cosine, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_legendre_column_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives the latitude part of the wave patterns of one order, for many degrees at once. You need it to build your own transform or to check a pattern.

**Inputs:** `m`: the order, at most 16384. `cosine`: the cosine of the colatitude, finite and in [-1, 1]. `out`: an output slice, not empty. It must not reach a degree above 16384.

**Result:** `out[i]` is the value for degree `m + i`, with unit norm and the Condon–Shortley sign.

**It fails when:** `cosine` is not finite or outside [-1, 1] (names `cosine`). `m` is above 16384 (names `m`). `out` reaches a degree above 16384 (names `out`). `out` is empty (a `Length` error naming `out`). `out` stays unchanged after an error.

### rmc_legendre_value

Entry arguments, in order: `size_t m, size_t degree, double x, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_legendre_value_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives one value of the latitude part of one wave pattern. You need it when you want one degree, not a whole column.

**Inputs:** `m`: the order, at most 16384. `degree`: from `m` to 16384. `x`: the cosine of the colatitude, finite and in [-1, 1].

**Result:** The orthonormal associated Legendre function of order `m` and degree `degree` at `x`.

**It fails when:** `degree` is below `m` or above 16384 (names `degree`). `x` is not finite or outside [-1, 1] (names `x`). `m` is above 16384 (names `m`).

### rmc_ring_weights

Entry arguments, in order: `int32_t rings_kind, size_t rings_count, size_t rings_lon, void *cosines, size_t cosines_len, void *weights, size_t weights_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_ring_weights_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives the rings and the weights for any of the four grid families. You need it when you want to see or reuse the rings that a transform uses.

**Inputs:** `rings`: a `Rings` value with the ring count, 1 to 65535 (at least 2 for Clenshaw–Curtis). `cosines` and `weights`: output slices, each with exactly that many items.

**Result:** The cosines of the colatitudes, from north to south, and the weights. The weights add up to 2.

**It fails when:** The ring count is outside 1 to 65535, or below 2 for Clenshaw–Curtis (it names `rings`). `cosines` or `weights` has a length that differs from the ring count (a `Length` error). Both buffers stay unchanged after an error.

### rmc_coefficient_index

Entry arguments, in order: `size_t top, size_t l, size_t m, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_coefficient_index_f32`: the same arguments with `float` for `double`.

**In plain words:** It tells where the coefficient of one degree and one order sits in the coefficient array. You need it to read or write a single coefficient.

**Inputs:** `top`: the top degree, at most `MAX_DEGREE`. `l`: the degree, at most `top`. `m`: the order, at most `l`.

**Result:** The index in the array. The array holds `(top+1)*(top+2)/2` items. Order zero comes first (degrees 0 to `top`), then order 1, and so on.

**It fails when:** `top` is above `MAX_DEGREE`, `l` is above `top`, or `m` is above `l`. The error names `top`, `l` or `m`.

### rmc_synthesis_at

Entry arguments, in order: `const void *coefficients, size_t coefficients_len, size_t top, double longitude, double cosine, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_synthesis_at_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives the value of the map at one point on the sphere, from the coefficients. You need it for a single location. For a whole grid use `synthesis`.

**Inputs:** `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree. `longitude`: finite, in radians. `cosine`: the cosine of the colatitude, finite and in [-1, 1].

**Result:** The real value `a_l0 Y_l0 + 2 Re(a_lm Y_lm)`, summed over all degrees and the positive orders.

**It fails when:** `top` or `coefficients` is invalid (a wrong length, a value that is not finite, or an order-zero item with an imaginary part). `longitude` is not finite. `cosine` is not finite or outside [-1, 1].

### rmc_synthesis

Entry arguments, in order: `const void *coefficients, size_t coefficients_len, size_t top, int32_t grid_kind, size_t grid_count, size_t grid_lon, void *map, size_t map_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_synthesis_f32`: the same arguments with `float` for `double`.

**In plain words:** It builds a map from coefficients on a ring grid. You need it to see the sky or the field that your coefficients describe.

**Inputs:** `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree, at most `MAX_DEGREE`. `grid`: a `Grid`. `map`: an output slice with `rings * longitudes` items. `scratch`: at least [`scratch_len`](#scratch_len) items.

**Result:** The real map, ring by ring from the north. Ring sample `j` has the longitude `2 pi j / longitudes`.

**It fails when:** `coefficients`, `top`, `grid`, `map` or `scratch` has a wrong length or value. A Gauss–Legendre grid needs `top+1` rings or more. The other families need `2*(top+1)` rings or more. Each grid needs `2*top+1` longitudes or more. All counts are at most 65535. `map` stays unchanged after a check error.

### rmc_analysis

Entry arguments, in order: `const void *map, size_t map_len, int32_t grid_kind, size_t grid_count, size_t grid_lon, size_t top, void *coefficients, size_t coefficients_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_analysis_f32`: the same arguments with `float` for `double`.

**In plain words:** It finds the coefficients of a map that you measured on a ring grid. You need it to learn which wave patterns the map holds.

**Inputs:** `map`: `rings * longitudes` finite values, ring by ring from the north. `grid`: a `Grid`. `top`: the top degree, at most `MAX_DEGREE`. `coefficients`: an output slice with `(top+1)*(top+2)/2` items. `scratch`: at least [`scratch_len`](#scratch_len) items.

**Result:** The complex coefficients for orders `m >= 0` in the order of [`coefficient_index`](#coefficient_index).

**It fails when:** `map`, `top`, `grid`, `coefficients` or `scratch` has a wrong length or value. A value of `map` that is not finite names `map`. The grid rules are those of [`synthesis`](#synthesis). The coefficients stay unchanged after a check error.

### rmc_synthesis_u

Entry arguments, in order: `const void *coefficients, size_t coefficients_len, const void *std_dev, size_t std_dev_len, size_t top, int32_t grid_kind, size_t grid_count, size_t grid_lon, void *map, size_t map_len, void *uncertainty, size_t uncertainty_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_synthesis_u_f32`: the same arguments with `float` for `double`.

**In plain words:** It builds the map like `synthesis` and also gives the uncertainty of each map value. You need it when your coefficients have known errors.

**Inputs:** The inputs of [`synthesis`](#synthesis), and `std_dev`: one non-negative value for all parts, or `2 * (top+1)*(top+2)/2` values that give the real and the imaginary part of each coefficient in turn. `uncertainty`: an output slice with the length of the map.

**Result:** The map, with the same bits as [`synthesis`](#synthesis), and the standard uncertainty of each map value.

**It fails when:** [`synthesis`](#synthesis) fails, or `std_dev` has a negative or non-finite value or a wrong length, or `uncertainty` has a wrong length. The outputs stay unchanged after a check error.

### rmc_analysis_u

Entry arguments, in order: `const void *map, size_t map_len, const void *std_dev, size_t std_dev_len, int32_t grid_kind, size_t grid_count, size_t grid_lon, size_t top, void *coefficients, size_t coefficients_len, void *variance, size_t variance_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_analysis_u_f32`: the same arguments with `float` for `double`.

**In plain words:** It finds the coefficients like `analysis` and also gives the uncertainty of each one. You need it when your map values have known errors.

**Inputs:** The inputs of [`analysis`](#analysis), and `std_dev`: one non-negative value for all samples, or one value for each map sample. `variance`: an output slice of `ComplexVariance` with `(top+1)*(top+2)/2` items.

**Result:** The coefficients, with the same bits as [`analysis`](#analysis), and for each one the variance of the real part, the variance of the imaginary part and their covariance.

**It fails when:** [`analysis`](#analysis) fails, or `std_dev` has a negative or non-finite value or a wrong length, or `variance` has a wrong length. The outputs stay unchanged after a check error.

### rmc_wigner_d

Entry arguments, in order: `size_t l, double beta, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_wigner_d_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives the table of numbers that says how the patterns of one degree mix when you tilt the sphere. You need it to build a rotation of your own.

**Inputs:** `l`: the degree, at most 1024. `beta`: the tilt angle in radians, finite. `out`: an output slice with exactly `(2*l+1)^2` items.

**Result:** The matrix `d^l_ab(beta)` in row order, with both orders `a` and `b` from `-l` to `l`. Each row has unit norm.

**It fails when:** `l` is above 1024, `beta` is not finite, or `out` has another length than `(2*l+1)^2`. The error names `l`, `beta` or `out`. `out` stays unchanged after a check error.

### rmc_rotate

Entry arguments, in order: `void *coefficients, size_t coefficients_len, size_t top, double alpha, double beta, double gamma, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_rotate_f32`: the same arguments with `float` for `double`.

**In plain words:** It turns a whole sky to a new orientation. You need it when you move from one coordinate frame to another, for example from the frame of the Earth to the frame of the sky.

**Inputs:** `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items, changed in place. `top`: the top degree, at most 1024. `alpha`, `beta`, `gamma`: the three angles in radians, each finite. `scratch`: at least `(2*top+1)^2 + 2*(top+1)` real items.

**Result:** The coefficients of the rotated map, written over the input.

**It fails when:** `coefficients`, `top`, an angle or `scratch` is invalid. The error names the argument. The coefficients stay unchanged after a check error.

### rmc_rotate_u

Entry arguments, in order: `void *coefficients, size_t coefficients_len, const void *std_dev, size_t std_dev_len, size_t top, double alpha, double beta, double gamma, void *uncertainty, size_t uncertainty_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_rotate_u_f32`: the same arguments with `float` for `double`.

**In plain words:** It rotates like `rotate` and also gives the uncertainty of each rotated coefficient. You need it when your coefficients have errors.

**Inputs:** The inputs of [`rotate`](#rotate), and `std_dev`: one non-negative value, or interleaved real and imaginary values for all coefficients. `uncertainty`: an output slice of `ComplexVariance` with one item for each coefficient.

**Result:** The rotated coefficients, with the same bits as [`rotate`](#rotate), and for each the variance of its real part, the variance of its imaginary part and the covariance.

**It fails when:** [`rotate`](#rotate) fails, or `std_dev` or `uncertainty` is invalid. Coefficients and uncertainty stay unchanged after a check error.

### rmc_power_spectrum

Entry arguments, in order: `const void *coefficients, size_t coefficients_len, size_t top, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_power_spectrum_f32`: the same arguments with `float` for `double`.

**In plain words:** It finds how strong the map is at each size of pattern. You need it to summarize a map in one curve, as is common for the sky.

**Inputs:** `coefficients`: `(top+1)*(top+2)/2` finite complex numbers, with real order-zero items. `top`: the top degree. `out`: an output slice with `top+1` items.

**Result:** `out[l]` is `C_l = (|a_l0|^2 + 2 sum over m>0 of |a_lm|^2) / (2*l+1)`, the mean squared coefficient of degree `l`.

**It fails when:** `top` is above `MAX_DEGREE`, `coefficients` is invalid, or `out` does not have `top+1` items. The error names `top`, `coefficients` or `out`. `out` stays unchanged after a check error.

### rmc_power_spectrum_u

Entry arguments, in order: `const void *coefficients, size_t coefficients_len, const void *std_dev, size_t std_dev_len, size_t top, void *out, size_t out_len, void *uncertainty, size_t uncertainty_len, void *noise_bias, size_t noise_bias_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_power_spectrum_u_f32`: the same arguments with `float` for `double`.

**In plain words:** It finds the power spectrum like `power_spectrum`, and also gives its uncertainty and the bias that noise adds. You need it when you measure a sky with noise.

**Inputs:** The inputs of [`power_spectrum`](#power_spectrum), and `std_dev`: one non-negative value, or interleaved real and imaginary values for all coefficients. `uncertainty` and `noise_bias`: output slices with `top+1` items each.

**Result:** The power, its standard uncertainty by the first derivative, and the noise bias, for each degree.

**It fails when:** [`power_spectrum`](#power_spectrum) fails, or `std_dev`, `uncertainty` or `noise_bias` is invalid. All outputs stay unchanged after a check error.

### rmc_spin_column

Entry arguments, in order: `int32_t spin, int32_t m, double theta, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_column_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives the spin-weighted patterns of one order for many degrees at once. You need it to build a transform of your own for fields with spin.

**Inputs:** `spin`: from -2 to 2. `m`: the order, with `|m|` at most 4096. `theta`: the colatitude in radians, finite. `out`: an output slice, not empty, that does not reach a degree above 4096.

**Result:** `out[i]` is the value for the degree `max(|m|, |spin|) + i`, without the factor `e^(i m phi)`.

**It fails when:** `spin`, `m` or `theta` is invalid, `out` is empty (a `Length` error), or `out` reaches a degree above 4096. `out` stays unchanged after an error.

### rmc_spin_value

Entry arguments, in order: `int32_t spin, int32_t m, size_t degree, double theta, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_value_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives one value of the spin-weighted pattern of one degree and order. You need it to check one pattern of a field with spin.

**Inputs:** `spin`: from -2 to 2. `m`: the order, as an integer, with `|m|` at most 4096. `degree`: from `max(|m|, |spin|)` to 4096. `theta`: the colatitude in radians, finite.

**Result:** The value without the factor `e^(i m phi)`.

**It fails when:** `spin`, `m` or `theta` is invalid, or `degree` is below `max(|m|, |spin|)` or above 4096. The error names the argument.

### rmc_equal_area_rings

Entry arguments, in order: `size_t n_side, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_equal_area_rings_f32`: the same arguments with `float` for `double`.

**In plain words:** It lists the rings of the equal-area pixel grid. For each ring it gives the cosine of the colatitude, the number of pixels and the first longitude. You need it to place the pixels.

**Inputs:** `n_side`: from 1 to 4096. `out`: an output slice with `3 * (4*n_side - 1)` items.

**Result:** Three values for each ring, from the north: the cosine of the colatitude of its pixel centres, the number of pixels, and the first longitude in radians.

**It fails when:** `n_side` is 0 or above 4096 (names `n_side`), or `out` has another length than `3 * (4*n_side - 1)` (a `Length` error). `out` stays unchanged after an error.

### rmc_spin_scratch_len

Entry arguments, in order: `size_t top, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_scratch_len_f32`: the same arguments with `float` for `double`.

**In plain words:** It tells how many work slots the spin transforms need. Call it before you make the scratch buffer.

**Inputs:** `top`: the top degree.

**Result:** `5 * top + 3`.

**It fails when:** It never fails. The transforms check `top`.

### rmc_equal_area_pixels

Entry arguments, in order: `size_t n_side, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_equal_area_pixels_f32`: the same arguments with `float` for `double`.

**In plain words:** It gives the number of pixels of the equal-area grid. You need it to make a map buffer of the right size.

**Inputs:** `n_side`: from 1 to 4096.

**Result:** `12 * n_side^2`.

**It fails when:** `n_side` is 0 or above 4096. The error names `n_side`.

### rmc_spin_coefficient_index

Entry arguments, in order: `size_t top, size_t l, int32_t m, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_coefficient_index_f32`: the same arguments with `float` for `double`.

**In plain words:** It tells where the coefficient of one degree and order sits in the coefficient array of a spin field. You need it to read or write one coefficient.

**Inputs:** `top`: the top degree, at most 4096. `l`: the degree, at most `top`. `m`: the order, from `-l` to `l`.

**Result:** The index in an array of `(top+1)^2` items. Orders run from `-top` to `top`, and the degrees rise inside each order.

**It fails when:** `top` is above 4096, `l` is above `top`, or `|m|` is above `l`. The error names `top`, `l` or `m`.

### rmc_spin_synthesis

Entry arguments, in order: `int32_t spin, const void *coefficients, size_t coefficients_len, size_t top, size_t n_side, void *map, size_t map_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_synthesis_f32`: the same arguments with `float` for `double`.

**In plain words:** It builds a map of a field with spin on the equal-area grid from its coefficients. You need it to see the field that your coefficients describe.

**Inputs:** `spin`: from -2 to 2. `coefficients`: `(top+1)^2` finite complex numbers. `top`: the top degree, at most 4096. `n_side`: from 1 to 4096. `map`: an output slice of `12*n_side^2` complex items. `scratch`: at least `5*top+3` items.

**Result:** The complex map, ring by ring from the north, each ring from its first longitude eastward.

**It fails when:** `spin`, `n_side`, `top` or a coefficient value is invalid (`InvalidInput`). `coefficients`, `map` or `scratch` has a wrong length (a `Length` error). `map` stays unchanged after an error.

### rmc_spin_analysis

Entry arguments, in order: `int32_t spin, const void *map, size_t map_len, size_t n_side, size_t top, void *coefficients, size_t coefficients_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_analysis_f32`: the same arguments with `float` for `double`.

**In plain words:** It finds the coefficients of a field with spin that you measured on the equal-area grid. You need it to see which patterns the field holds.

**Inputs:** `spin`: from -2 to 2. `map`: `12*n_side^2` complex values. `n_side`: from 1 to 4096. `top`: the top degree, at most 4096. `coefficients`: an output slice with `(top+1)^2` items. `scratch`: at least `5*top+3` items.

**Result:** The complex coefficients. Coefficients of a degree below `|spin|` are set to zero.

**It fails when:** The errors of [`spin_synthesis`](#spin_synthesis), and `map` has a value that is not finite. `coefficients` stays unchanged after an error.

### rmc_spin_analysis_refined

Entry arguments, in order: `int32_t spin, const void *map, size_t map_len, size_t n_side, size_t top, size_t iterations, void *coefficients, size_t coefficients_len, void *residual, size_t residual_len, void *delta, size_t delta_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_analysis_refined_f32`: the same arguments with `float` for `double`.

**In plain words:** It finds the coefficients like `spin_analysis` and then repeats the analysis on the part that is left over, to make the error smaller. You need it when the plain analysis is not accurate enough.

**Inputs:** The inputs of [`spin_analysis`](#spin_analysis) and `iterations`: the number of repeats. `buffers`: a `RefineBuffers` value with `residual` (the length of the map), `delta` (the length of the coefficients) and `scratch` (`5*top+3` items).

**Result:** The coefficients after the repeats.

**It fails when:** The errors of [`spin_analysis`](#spin_analysis), or `residual` or `delta` has a wrong length (a `Length` error).

### rmc_spin_synthesis_u

Entry arguments, in order: `int32_t spin, const void *coefficients, size_t coefficients_len, const void *std_dev, size_t std_dev_len, size_t top, size_t n_side, void *map, size_t map_len, void *variance, size_t variance_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_synthesis_u_f32`: the same arguments with `float` for `double`.

**In plain words:** It builds the spin map like `spin_synthesis` and also gives the variance of each pixel. You need it when your coefficients have errors.

**Inputs:** The inputs of [`spin_synthesis`](#spin_synthesis), and `std_dev`: one non-negative value, or `2 * (top+1)^2` values (real and imaginary for each coefficient in turn). `variance`: an output slice of `ComplexVariance` with the length of the map.

**Result:** The map with the same bits as [`spin_synthesis`](#spin_synthesis), and for each pixel the variance of the real part, of the imaginary part and their covariance.

**It fails when:** [`spin_synthesis`](#spin_synthesis) fails, or `std_dev` has a negative or non-finite value or a wrong length, or `variance` has a wrong length. Outputs stay unchanged after an error.

### rmc_spin_analysis_u

Entry arguments, in order: `int32_t spin, const void *map, size_t map_len, const void *std_dev, size_t std_dev_len, size_t n_side, size_t top, void *coefficients, size_t coefficients_len, void *variance, size_t variance_len, void *scratch, size_t scratch_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_spin_analysis_u_f32`: the same arguments with `float` for `double`.

**In plain words:** It finds the spin coefficients like `spin_analysis` and also gives the variance of each one. You need it when the pixels of your map have errors.

**Inputs:** The inputs of [`spin_analysis`](#spin_analysis), and `std_dev`: one non-negative value, or `2 * 12 * n_side^2` values (real and imaginary for each pixel in turn). `variance`: an output slice of `ComplexVariance` with the length of the coefficients.

**Result:** The coefficients with the same bits as [`spin_analysis`](#spin_analysis), and for each one the variance of the real part, of the imaginary part and their covariance.

**It fails when:** [`spin_analysis`](#spin_analysis) fails, or `std_dev` has a negative or non-finite value or a wrong length, or `variance` has a wrong length. Outputs stay unchanged after an error.

### rmc_polar

Entry arguments, in order: `double value_re, double value_im, double variance_re, double variance_im, double variance_cov, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_polar_f32`: the same arguments with `float` for `double`.

**In plain words:** It turns a complex number and its uncertainty into a size and an angle, each with its own uncertainty. You need it when you want the amplitude and the phase of one coefficient.

**Inputs:** `value`: a finite `Complex`. `variance`: a `ComplexVariance` with finite values and non-negative variances.

**Result:** A `Polar` value: the amplitude, its standard uncertainty, the phase in radians from `-pi` to `pi`, and its standard uncertainty in radians.

**It fails when:** `value` or `variance` is not finite, a variance is negative, or `value` is zero within its uncertainty. In the last case the squared amplitude is not above the largest variance in any direction, so the phase has no meaning. All give an `InvalidInput` error.

### rmc_grid_scratch_len

Entry arguments, in order: `int32_t grid_kind, size_t grid_count, size_t grid_lon, size_t top, void *out, size_t out_len`. Each slice is a pointer to the first item, then its length by value. The call returns the status.
The 32-bit entry is `rmc_grid_scratch_len_f32`: the same arguments with `float` for `double`.

**In plain words:** It tells how many work slots a transform needs for a given grid and top degree. Call it before you make the scratch buffer. It is a method of `Grid`.

**Inputs:** `self`: a `Grid` (a ring family with its ring count, and the number of longitudes). `top`: the top degree, at most `MAX_DEGREE`.

**Result:** The number of real slots, `2*rings + top+1 + 2*n + 4*next_power_of_two(2*n-1)`, where `n` is the number of longitudes. The same number serves for all transforms, with or without uncertainty.

**It fails when:** `top` or the grid is not supported. Gauss–Legendre needs at least `top+1` rings. The other families need at least `2*(top+1)` rings. Each grid needs at least `2*top+1` longitudes. Ring and longitude counts are at most 65535. The error names `top` or `grid`.

## Release notes

- First release: entries for every function of the C header, in `double` and `float` forms, with the `_u` forms.

## Source

https://github.com/ricemath/ricemath-sht/tree/main/cobol

Licence: MIT OR Apache-2.0.
