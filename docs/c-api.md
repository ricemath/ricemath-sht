# C API

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

Build with `cargo build --offline --release -p ricemath-sht-capi`.
The static library is `target/release/libricemath_sht_capi.a`.
A platform shared library is built too. The header is `capi/include/ricemath_sht.h`.

Link a C99 program as follows:

~~~sh
gcc -std=c99 -I capi/include capi/tests/example.c \
  target/release/libricemath_sht_capi.a -ldl -lpthread -lm -o example
./example
~~~

The example prints `index=4`.
The static library needs the platform system libraries.
Use the shared library with `-L target/release -lricemath_sht_capi`.
Set the platform library search path when using the shared library.
The shared library names itself by its short name (`libricemath_sht_capi.so` on Linux, `@rpath/libricemath_sht_capi.dylib` on macOS). A program finds it through an rpath or a standard folder, not through the build folder.

## Prebuilt archives

You do not need a Rust toolchain to use the C library.
Each release has one archive for each platform below, and one file `SHA256SUMS` for all of them.
Each archive holds the shared and static libraries in `lib/`, the header in `include/`, and the licences.

Platforms:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Linux and macOS archives are `.tar.gz` files. Windows archives are `.zip` files.

Archives for a fixed processor level have `-<level>` at the end of the name. Each one gives the same result bits as the normal archive: it is built with fused multiply-add off, and its tests replay the fixtures before it is packed.

| Archive | Level | Use |
|---|---|---|
| `ricemath-sht-capi-<version>-<platform>` | baseline | Normal and recommended. Runs on every processor of the platform. |
| `ricemath-sht-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | x86-64-v3 | Linux, processors with AVX2. |
| `ricemath-sht-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | x86-64-v4 | Linux, processors with AVX-512. |
| `ricemath-sht-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | Windows, processors with AVX2. |
| `ricemath-sht-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | Windows, processors with AVX-512. |

To see the level of a processor: on Linux, run `grep -o -w -E 'avx2|avx512f' /proc/cpuinfo | sort -u` (`avx2` means v3, `avx512f` means v4), or run `python3 -I tools/c_cpu_level.py x86-64-v3` and read its exit code (0 means yes). On Windows, run `python tools/c_cpu_level.py x86-64-v4`. A build machine without v4 builds the v4 archive but does not run it; the release text says so.

To use an archive:

1. Download the archive for your platform and `SHA256SUMS` from the release page.
2. Check it with `sha256sum -c SHA256SUMS --ignore-missing`.
3. Unpack it.
4. Compile with `-I <folder>/include` and link with `<folder>/lib/libricemath_sht_capi.a`, or with `-L <folder>/lib -lricemath_sht_capi` for the shared library.
5. On Windows, link `ricemath_sht_capi.dll.lib` and keep the DLL on the `PATH`.

## Calls and storage

Each function takes its argument struct by value, then an optional detail pointer.
Pass NULL when no detail is needed.
Each buffer is a pointer and a length. Lengths count elements, not bytes.
Even a scalar result uses an output buffer with length one.
All output and work elements must be initialized before the call.
A null buffer pointer is valid only with length zero.
Pointers must have the alignment of their element type.
Storage must remain live for the whole call. Mutable storage must be exclusive.
Input buffers may overlap each other. Other overlaps are errors.
The detail buffer must not overlap any buffer.
An overlap returns an error without writing the detail.

Unsuffixed functions use double. The _f32 functions use float.
Each has its own argument struct.
For example, rm_sht_analysis_f32 takes rm_sht_analysis_f32_args.
The generated header defines all fields.
C size_t maps Rust usize. C int32_t maps Rust i32.
The generic Rust float parameter maps to double or float.
This Rust API has no 128-bit integer arguments or text results.
Complex values have real and imaginary fields.
C aggregate initialization replaces the Rust Complex::new constructor.

Grid kind is 0 for Gauss-Legendre, 1 for Clenshaw-Curtis,
2 for Fejer, and 3 for Driscoll-Healy.
Count is the ring count. Longitudes is the sample count on each ring.
Ring_weights ignores longitudes.
Real map coefficients use nonnegative order, order first, then degree.
Order-zero imaginary parts must be zero. Spin transforms use signed orders.
The Rust library docs give the normalization and degree limits.

## Buffers and units

For a real transform at degree top, coefficients have
(top+1)*(top+2)/2 complex elements.
Map buffers have grid.count*grid.longitudes real elements.
Use rm_sht_grid_scratch_len for scratch size.
A real uncertainty buffer has one element per output.
A complex variance buffer has one triple per output.

A spin transform has (top+1)*(top+1) complex coefficients.
Its map has 12*n_side*n_side complex elements.
Use rm_sht_spin_scratch_len for scratch size.
Refined analysis needs residual with the map length and delta with the coefficient length.
Equal-area ring output has 3*(4*n_side-1) real elements.
Rotation scratch needs (2*top+1)*(2*top+1)+2*(top+1) real elements.
Wigner output has (2*l+1)*(2*l+1) real elements.
Power output, its uncertainty, and noise bias each have top+1 elements.

Transform kernels are dimensionless, so transforms preserve sample units.
Variance and covariance have squared sample units.
Polar amplitude and its standard uncertainty have the value unit.
Polar phase and its standard uncertainty are in radians.
Quadrature weights integrate over the dimensionless cosine coordinate.

## Functions

Each name below has both an unsuffixed and an _f32 export.
The input and output names match the Rust function.
The out buffer of a scalar function holds its result.

### rm_sht_gauss_legendre_rings

Writes ring cosines and quadrature weights. Both buffers have the same length.

Fields: `cosines`, `weights`.

### rm_sht_legendre_column

Writes degrees m through m + out.len - 1. Input cosine is dimensionless.

Fields: `m`, `cosine`, `out`.

### rm_sht_legendre_value

Returns the normalized associated Legendre value at cosine x.

Fields: `m`, `degree`, `x`, `out`.

### rm_sht_ring_weights

Writes ring cosines and quadrature weights for the selected family.

Fields: `rings`, `cosines`, `weights`.

### rm_sht_coefficient_index

Returns the index in order-first triangular storage. Orders are nonnegative.

Fields: `top`, `l`, `m`, `out`.

### rm_sht_synthesis_at

Returns one real map sample. Longitude is in radians. Cosine is dimensionless.

Fields: `coefficients`, `top`, `longitude`, `cosine`, `out`.

### rm_sht_synthesis

Writes a real map, ring first and then longitude.

Fields: `coefficients`, `top`, `grid`, `map`, `scratch`.

### rm_sht_analysis

Writes the nonnegative-order harmonic coefficients of a real map.

Fields: `map`, `grid`, `top`, `coefficients`, `scratch`.

### rm_sht_synthesis_u

Writes synthesis values and their standard uncertainties.

Fields: `coefficients`, `std_dev`, `top`, `grid`, `map`, `uncertainty`, `scratch`.

### rm_sht_analysis_u

Writes analysis values and complex variances and covariances.

Fields: `map`, `std_dev`, `grid`, `top`, `coefficients`, `variance`, `scratch`.

### rm_sht_wigner_d

Writes the (2l+1) squared Wigner matrix, row first. Beta is in radians.

Fields: `l`, `beta`, `out`.

### rm_sht_rotate

Rotates coefficients in place. Euler angles alpha, beta and gamma are in radians.

Fields: `coefficients`, `top`, `alpha`, `beta`, `gamma`, `scratch`.

### rm_sht_rotate_u

Rotates coefficients in place and writes complex variances and covariances.

Fields: `coefficients`, `std_dev`, `top`, `alpha`, `beta`, `gamma`, `uncertainty`, `scratch`.

### rm_sht_power_spectrum

Writes power at each degree. Its unit is the squared coefficient unit.

Fields: `coefficients`, `top`, `out`.

### rm_sht_power_spectrum_u

Writes power, standard uncertainty, and additive noise bias.

Fields: `coefficients`, `std_dev`, `top`, `out`, `uncertainty`, `noise_bias`.

### rm_sht_spin_column

Writes a spin-weighted column without the longitude factor. Theta is in radians.

Fields: `spin`, `m`, `theta`, `out`.

### rm_sht_spin_value

Returns one spin-weighted value without the longitude factor. Theta is in radians.

Fields: `spin`, `m`, `degree`, `theta`, `out`.

### rm_sht_equal_area_rings

Writes triples of cosine, pixel count and first longitude in radians.

Fields: `n_side`, `out`.

### rm_sht_spin_scratch_len

Returns 5 * top + 3 scratch elements. Overflow returns status 3.

Fields: `top`, `out`.

### rm_sht_equal_area_pixels

Returns the number of pixels, 12 * n_side squared.

Fields: `n_side`, `out`.

### rm_sht_spin_coefficient_index

Returns the signed-order harmonic index for degree l and order m.

Fields: `top`, `l`, `m`, `out`.

### rm_sht_spin_synthesis

Writes the complex map on equal-area rings.

Fields: `spin`, `coefficients`, `top`, `n_side`, `map`, `scratch`.

### rm_sht_spin_analysis

Writes signed-order coefficients from an equal-area complex map.

Fields: `spin`, `map`, `n_side`, `top`, `coefficients`, `scratch`.

### rm_sht_spin_analysis_refined

Writes coefficients with the stated number of residual corrections. It uses residual, delta and scratch buffers.

Fields: `spin`, `map`, `n_side`, `top`, `iterations`, `coefficients`, `residual`, `delta`, `scratch`.

### rm_sht_spin_synthesis_u

Writes the complex map with exact variances and covariances.

Fields: `spin`, `coefficients`, `std_dev`, `top`, `n_side`, `map`, `variance`, `scratch`.

### rm_sht_spin_analysis_u

Writes coefficients with exact variances and covariances.

Fields: `spin`, `map`, `std_dev`, `n_side`, `top`, `coefficients`, `variance`, `scratch`.

### rm_sht_polar

Returns amplitude, phase, and their standard uncertainties. Phase is in radians.

Fields: `value`, `variance`, `out`.

### rm_sht_grid_scratch_len

Returns the required real-transform scratch length in real elements.

Fields: `grid`, `top`, `out`.


## Vector, Wigner and mask functions

These exports follow the same rules as above. Each has an _f32 export.
The work buffers named `work` hold `double` values in both precisions.

### rm_sht_vector_work_len

Returns the complex work length of the vector functions.

Fields: `top`, `n_side`, `out`.

### rm_sht_vector_synthesis

Writes the north and east parts of a wind map from gradient and curl coefficients. Units follow `radius`.

Fields: `gradient`, `curl`, `top`, `radius`, `n_side`, `north`, `east`, `work`, `scratch`.

### rm_sht_gradient_field

Writes the north and east parts of the gradient of a scalar field.

Fields: `coefficients`, `top`, `radius`, `n_side`, `north`, `east`, `work`, `scratch`.

### rm_sht_vector_analysis

Writes gradient and curl coefficients from a wind map. `iterations` sets the refinement count.

Fields: `north`, `east`, `n_side`, `top`, `radius`, `iterations`, `gradient`, `curl`, `work`, `scratch`.

### rm_sht_divergence

Writes the coefficients of the divergence of a wind map.

Fields: `north`, `east`, `n_side`, `top`, `radius`, `iterations`, `out`, `work`, `scratch`.

### rm_sht_vertical_curl

Writes the coefficients of the vertical curl of a wind map.

Fields: `north`, `east`, `n_side`, `top`, `radius`, `iterations`, `out`, `work`, `scratch`.

### rm_sht_laplacian

Multiplies each coefficient by the Laplace eigenvalue, in place.

Fields: `coefficients`, `top`, `radius`.

### rm_sht_inverse_laplacian

Divides each coefficient by the Laplace eigenvalue, in place. Degree 0 becomes zero.

Fields: `coefficients`, `top`, `radius`.

### rm_sht_gaussian_smooth

Smooths the coefficients with a Gaussian of width `sigma` in radians, in place.

Fields: `coefficients`, `top`, `radius`, `sigma`.

### rm_sht_laplacian_u

Like rm_sht_laplacian, with exact variances.

Fields: `coefficients`, `std_dev`, `top`, `radius`, `uncertainty`.

### rm_sht_inverse_laplacian_u

Like rm_sht_inverse_laplacian, with exact variances.

Fields: `coefficients`, `std_dev`, `top`, `radius`, `uncertainty`.

### rm_sht_gaussian_smooth_u

Like rm_sht_gaussian_smooth, with exact variances.

Fields: `coefficients`, `std_dev`, `top`, `radius`, `sigma`, `uncertainty`.

### rm_sht_wigner_3j

Returns one Wigner 3j symbol. A forbidden combination gives 0.

Fields: `j1`, `j2`, `j3`, `m1`, `m2`, `m3`, `out`.

### rm_sht_wigner_3j_range

Returns the smallest j3 and the count of j3 values. `out` has 2 elements.

Fields: `j1`, `j2`, `m1`, `m2`, `out`.

### rm_sht_wigner_3j_all

Writes the symbols for every j3. `first` receives the smallest j3.

Fields: `j1`, `j2`, `m1`, `m2`, `out`, `first`.

### rm_sht_clebsch_gordan

Returns one Clebsch-Gordan coefficient.

Fields: `j1`, `m1`, `j2`, `m2`, `j`, `m`, `out`.

### rm_sht_gaunt

Returns the Gaunt coefficient of three spherical harmonics.

Fields: `l1`, `l2`, `l3`, `m1`, `m2`, `m3`, `out`.

### rm_sht_mask_coupling

Writes the mode-coupling matrix of a mask power spectrum `w`, row by row.

Fields: `w`, `top`, `out`.

### rm_sht_bin_matrix

Bins a coupling matrix by the degree edges.

Fields: `m`, `top`, `edges`, `out`.

### rm_sht_bin_spectrum

Averages a spectrum over the degree edges.

Fields: `c`, `edges`, `out`.

### rm_sht_decouple_work_len

Returns the double-precision work length of rm_sht_decouple.

Fields: `n`, `out`.

### rm_sht_decouple

Solves the binned coupling matrix for the sky spectrum. A matrix that cannot be solved gives an input error naming `k`.

Fields: `k`, `n`, `c`, `work`, `out`.

### rm_sht_decouple_u

Like rm_sht_decouple, with the exact standard deviation of the result.

Fields: `k`, `n`, `c`, `std_dev`, `work`, `out`, `uncertainty`.

### rm_sht_apodised_cap

Returns the value of the apodised cap mask at the colatitude `theta`.

Fields: `theta`, `radius`, `width`, `out`.

### rm_sht_apodised_cap_work_len

Returns the double-precision work length of rm_sht_apodised_cap_spectrum.

Fields: `top`, `out`.

### rm_sht_apodised_cap_spectrum

Writes the power spectrum of an apodised cap mask.

Fields: `radius`, `width`, `top`, `work`, `out`.

## Uncertainty

Each measured-sample operation has an explicit _u function.
For example, rm_sht_synthesis_u_f32 uses float.
Std_dev has one finite, nonnegative standard uncertainty for all sample parts,
or one value for each part.
Complex inputs use interleaved real and imaginary deviations.
Errors of different samples and of their real and imaginary parts are independent.
A wrong std_dev gives an input or length error that names std_dev.

Linear variances are exact sums of squared kernels.
Real outputs report standard uncertainty.
Complex outputs report variance of the real part, variance of the imaginary part,
and their covariance.
Power and polar uncertainty use the first derivative.
Power noise bias is an exact additive noise bias.
Polar returns an error when a value is zero within its uncertainty.
It then gives no phase number.
The value path has the same bits as the plain function.
Zero deviations give zero uncertainty.

## Errors and concurrency

All functions return int32_t status:

| Status | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Invalid input, alignment, grid kind, or overlap |
| 2 | Wrong length |
| 3 | Integer size or address range overflow |
| 4 | Null nonempty buffer |
| 5 | Internal failure |

On error, result and work buffers are unchanged.
Detail contains status, argument name and reason in zero-terminated UTF-8.
On success, detail is unchanged.
No detail is written when its pointer is null, misaligned, or overlapping.
A C caller must supply live storage. Address checks cannot prove this.

There is no thread-local state. Each call uses caller storage.
Normal calls allocate no memory.
The boundary catches Rust unwinding panics and returns status 5.
Keep the default unwind panic strategy for this containment.
Concurrent calls must use separate mutable storage.

## Complete example

~~~c
#include "ricemath_sht.h"
#include <stdio.h>

int main(void)
{
    size_t result = 0;
    const rm_sht_coefficient_index_args args = { 2, 2, 1, { &result, 1 } };
    if (rm_sht_coefficient_index(args, NULL) != RM_SHT_OK) {
        return 1;
    }
    (void)printf("index=%zu\n", result);
    return 0;
}

~~~

The output is:

~~~text
index=4
~~~

## Fixture results file

The program `wasm/examples/fixture_results.rs` prints the results of the Rust core for every row of `tests/fixtures/values.tsv`.
Run it from the repository root:

~~~sh
cargo run --offline --locked --quiet -p ricemath-sht-wasm --example fixture_results
~~~

Fields are separated by tabs. Each result line has eight fields:

1. `R`.
2. The type: `f64`, `f32`, or `text` for a function with text or integers only.
3. The function number: the position of the function name in the sorted list of the names in the fixture file, from 0.
4. The function name, a `:`, and the fixture case. A row has no case name, so the case is its line number in the fixture file.
5. The arguments, a list separated by commas.
6. The results, a list separated by commas. An empty list is `-`.
7. The status: the C status number. 0 is success.
8. The name of the detail field that the C function sets, or `-`.

A floating-point number is its bits as 16 (f64) or 8 (f32) hexadecimal digits.
An integer is `i` and its decimal digits.
A text is `t` and its UTF-8 bytes as hexadecimal digits.
A complex number is two numbers.
A slice argument is `n` and its length, then its elements.
The last line is `END`, a tab, and the number of `R` lines.
The program ends with a failure status when a result does not agree with the fixture value.

## Release notes

The list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sht/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

The plain form uses `double`. The `_f32` form uses `float` for real inputs and results.
The `_ratio` form takes `rm_ratio { int64_t num; int64_t den; }` for each scalar real input.
A zero denominator is an input error. A negative denominator is valid.
The `_i64` form takes `int64_t` for those inputs. An `int32_t` enters it without loss.
Use `_i64` because C converts an `int64_t` to `double` without a message, even above 2^53.
Both forms reject integral inputs that `double` cannot hold exactly, including 2^53 + 1.
Errors leave result buffers unchanged.

The forms follow [the shared index](number-forms.tsv).
All ratio forms in this index are rounded forms. They round a nonintegral ratio once to `double`.
They return the plain result type, rather than an exact `rm_ratio` result.
There are no exact-result formulas in the present index.
Buffers and structures keep their double-precision element types in these forms.
They need no conversion buffer and no new allocation.
The `_f32` form cannot accept a value above the finite range of `float`.
An infinite input is checked by the same domain rule as the plain form.

The example below prints the output of one call for each form.

~~~c
#include "ricemath_sht.h"
#include <stdio.h>

int main(void)
{
    double plain = 0.0;
    float single = 0.0f;
    double ratio = 0.0;
    double integer = 0.0;
    rm_sht_legendre_value_args a = {0, 0, 0.0, {&plain, 1}};
    rm_sht_legendre_value_f32_args b = {0, 0, 0.0f, {&single, 1}};
    rm_sht_legendre_value_ratio_args c = {0, 0, {0, 1}, {&ratio, 1}};
    rm_sht_legendre_value_i64_args d = {0, 0, 0, {&integer, 1}};
    if (rm_sht_legendre_value(a, NULL) != RM_SHT_OK ||
        rm_sht_legendre_value_f32(b, NULL) != RM_SHT_OK ||
        rm_sht_legendre_value_ratio(c, NULL) != RM_SHT_OK ||
        rm_sht_legendre_value_i64(d, NULL) != RM_SHT_OK) {
        return 1;
    }
    (void)printf("plain=%.6f f32=%.6f ratio=%.6f i64=%.6f\n",
                 plain, (double)single, ratio, integer);
    return 0;
}
~~~

~~~text
plain=0.282095 f32=0.282095 ratio=0.282095 i64=0.282095
~~~

Ratio and integer forms are absent for the following groups.

- `legendre_column`, `mask_coupling`, `bin_matrix`, `bin_spectrum`, `decouple`,
  `apodised_cap_spectrum`, `wigner_d`, `rotate`, `spin_column`, `analysis`,
  `vector_synthesis`, and `gradient_field`: the shared index disables these forms.
  Their current buffer conversion tests do not meet the lint rules.
- `power_spectrum`, `spin_synthesis`, `spin_analysis`, `spin_analysis_refined`,
  `synthesis`, and `polar`: the shared index gives no exact input form for their complex structures.
- `wigner_3j`, `wigner_3j_all`, `clebsch_gordan`, and `gaunt`: inputs are already integers.
- Ring constructors, index functions, range functions, and work-length functions
  have no scalar real input to replace.

All listed native `f32` forms are present. A dash in the shared index creates no new form.

`bin_spectrum_u`: Not exported. The C form comes with its own task.
