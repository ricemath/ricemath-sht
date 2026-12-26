# ricemath-sht for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

This library turns a map on a sphere, such as a map of the sky or of the Earth, into a short list of smooth wave patterns, and turns the patterns back into a map. It can also rotate the patterns, measure their power, work with spin fields, and carry measurement errors through each step. The Perl module `Math::RiceMath::Sht` calls the C library. For the long explanation of the words, see [functions.md](pages/functions.md).

## Install

- The module is not on CPAN. Use it from a clone of the repository.
- You need Perl 5.20 or newer and the module `FFI::Platypus` (version 2.00 or newer). `Test2::V0` is needed to run the tests.
- Build the C library: `cargo build --release -p ricemath-sht-capi`.
- Tell the module where the library is. Set `RICEMATH_SHT_LIB` to the path of the shared library. If you do not set it, the module looks in `target/release`.
- Run your script with `perl -Iperl/lib your_script.pl`.

## Quick start

The script below calls eight functions and catches one error. The output is kept equal to the text block that follows it by the test `perl/t/20-docs.t`.

```perl
package main;
use strict;
use warnings;
use Math::RiceMath::Sht qw(
    legendre_value gauss_legendre_rings polar equal_area_pixels spin_coefficient_index
    wigner_3j vector_work_len laplacian
);

my @value = (0);
legendre_value( 0, 2, 0.5, \@value );
printf "legendre_value(0, 2, 0.5) = %.6f\n", $value[0];

my @cosine = (0) x 3;
my @weight = (0) x 3;
gauss_legendre_rings( \@cosine, \@weight );
printf "weight sum of 3 rings = %.6f\n", $weight[0] + $weight[1] + $weight[2];

my $polar = polar( [ 3, 4 ], [ 0, 0, 0 ] );
printf "polar(3+4i) amplitude = %.6f\n", $polar->{amplitude};

printf "equal_area_pixels(4) = %d\n",            equal_area_pixels(4);
printf "spin_coefficient_index(3, 2, 1) = %d\n", spin_coefficient_index( 3, 2, 1 );

printf "wigner_3j(1, 1, 0, 0, 0, 0) = %.6f\n", wigner_3j( 1, 1, 0, 0, 0, 0 );
printf "vector_work_len(1, 1) = %d\n",         vector_work_len( 1, 1 );

my @coefficients = ( 0, 0, 1, 0, 0, 0 );
laplacian( \@coefficients, 1, 2.0 );
printf "laplacian degree 1 = %.6f\n", $coefficients[2];

my $ok    = eval { legendre_value( 0, 3, 2.0, [0] ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Sht::Error::Invalid') ) {
    print "caught: $error\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
legendre_value(0, 2, 0.5) = -0.078848
weight sum of 3 rings = 2.000000
polar(3+4i) amplitude = 5.000000
equal_area_pixels(4) = 192
spin_coefficient_index(3, 2, 1) = 11
wigner_3j(1, 1, 0, 0, 0, 0) = -0.577350
vector_work_len(1, 1) = 32
laplacian degree 1 = -0.500000
caught: Invalid: field x: must be finite and in [-1, 1]
```

## Functions

Each function also has a float twin with the suffix `_f32` (for example `legendre_value_f32`). The twin has the same arguments and uses `float` in the C library. An output argument is an array ref that the call fills. A complex array is a flat list of re, im pairs. Angles are in radians.

| Function | Float twin | What it does |
| --- | --- | --- |
| [`legendre_column`](#legendre_column) | `legendre_column_f32` | Fills C<out> with the normalized associated Legendre column of order C<m>. |
| [`legendre_value`](#legendre_value) | `legendre_value_f32` | Puts one normalized associated Legendre value in C<out>. |
| [`gauss_legendre_rings`](#gauss_legendre_rings) | `gauss_legendre_rings_f32` | Fills the Gauss-Legendre nodes and weights. The length of C<cosines> sets the ring count. |
| [`polar`](#polar) | `polar_f32` | Gives the polar form of a complex value as a hash ref with the keys |
| [`wigner_d`](#wigner_d) | `wigner_d_f32` | Fills C<out> with the Wigner d matrix of degree C<l>. |
| [`rotate`](#rotate) | `rotate_f32` | Rotates the coefficients in place by the Euler angles. |
| [`rotate_u`](#rotate_u) | `rotate_u_f32` | Rotates the coefficients in place and gives the covariance in C<uncertainty>. |
| [`power_spectrum`](#power_spectrum) | `power_spectrum_f32` | Fills C<out> with the power for each degree. |
| [`power_spectrum_u`](#power_spectrum_u) | `power_spectrum_u_f32` | Fills the power, its uncertainty and the noise bias for each degree. |
| [`spin_column`](#spin_column) | `spin_column_f32` | Fills C<out> (one value) with the spin-weighted function of order C<m> at colatitude C<theta>. |
| [`spin_value`](#spin_value) | `spin_value_f32` | Returns the spin-weighted function of one degree. |
| [`equal_area_rings`](#equal_area_rings) | `equal_area_rings_f32` | Fills C<out> with three values for each of the C<4 n_side - 1> rings: the cosine of the colatitude, the pixel count and the first longitude. |
| [`spin_scratch_len`](#spin_scratch_len) | `spin_scratch_len_f32` | Returns the scratch length that the spin transforms need for C<top>. |
| [`equal_area_pixels`](#equal_area_pixels) | `equal_area_pixels_f32` | Returns the pixel count C<12 n_side**2> of the equal-area grid. |
| [`spin_coefficient_index`](#spin_coefficient_index) | `spin_coefficient_index_f32` | Returns the index of degree C<l> and signed order C<m> in a spin coefficient array. |
| [`spin_synthesis`](#spin_synthesis) | `spin_synthesis_f32` | Fills the complex C<map> of the equal-area grid from the coefficients. |
| [`spin_analysis`](#spin_analysis) | `spin_analysis_f32` | Fills the coefficients from the complex C<map> of the equal-area grid. |
| [`spin_analysis_refined`](#spin_analysis_refined) | `spin_analysis_refined_f32` | Analyzes like C<spin_analysis> and repeats on the residual. C<buffers> is a hash ref with the array refs C<residual>, C<delta> and C<scratch>. |
| [`spin_synthesis_u`](#spin_synthesis_u) | `spin_synthesis_u_f32` | Synthesizes the map and gives its complex variance triples in C<variance>. |
| [`spin_analysis_u`](#spin_analysis_u) | `spin_analysis_u_f32` | Analyzes the map and gives the complex variance triples of the coefficients in C<variance>. |
| [`ring_weights`](#ring_weights) | `ring_weights_f32` | Fills the ring cosines and weights. C<rings> is C<[kind, count]>: kind 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy. |
| [`coefficient_index`](#coefficient_index) | `coefficient_index_f32` | Returns the index of degree C<l> and order C<m> in a real coefficient array. |
| [`synthesis_at`](#synthesis_at) | `synthesis_at_f32` | Returns the value of the real map at one point. |
| [`synthesis`](#synthesis) | `synthesis_f32` | Fills the real C<map> from the coefficients. C<grid> is C<[kind, count, longitudes]>. |
| [`analysis`](#analysis) | `analysis_f32` | Fills the coefficients from the real C<map>. |
| [`synthesis_u`](#synthesis_u) | `synthesis_u_f32` | Synthesizes the map and gives its standard uncertainty in C<uncertainty>. |
| [`analysis_u`](#analysis_u) | `analysis_u_f32` | Analyzes the map and gives the complex variance triples of the coefficients in C<variance>. |
| [`vector_work_len`](#vector_work_len) | `vector_work_len_f32` | Gives the complex work length of the vector functions as a number. |
| [`vector_synthesis`](#vector_synthesis) | `vector_synthesis_f32` | Fills `north` and `east` with the wind map of the gradient and curl coefficients. `radius` is the sphere radius in any length unit. `work` and `scratch` are caller buffers. |
| [`gradient_field`](#gradient_field) | `gradient_field_f32` | Fills `north` and `east` with the gradient of a scalar field. |
| [`vector_analysis`](#vector_analysis) | `vector_analysis_f32` | Fills `gradient` and `curl` with the coefficients of a wind map. `iterations` sets the refinement count. |
| [`divergence`](#divergence) | `divergence_f32` | Fills `out` with the coefficients of the divergence of a wind map. |
| [`vertical_curl`](#vertical_curl) | `vertical_curl_f32` | Fills `out` with the coefficients of the vertical curl of a wind map. |
| [`laplacian`](#laplacian) | `laplacian_f32` | Multiplies each coefficient by the Laplace eigenvalue, in place. |
| [`laplacian_u`](#laplacian_u) | `laplacian_u_f32` | Like `laplacian`, and fills `uncertainty` with exact variances. |
| [`inverse_laplacian`](#inverse_laplacian) | `inverse_laplacian_f32` | Divides each coefficient by the Laplace eigenvalue, in place. Degree 0 becomes zero. |
| [`inverse_laplacian_u`](#inverse_laplacian_u) | `inverse_laplacian_u_f32` | Like `inverse_laplacian`, and fills `uncertainty` with exact variances. |
| [`gaussian_smooth`](#gaussian_smooth) | `gaussian_smooth_f32` | Smooths the coefficients with a Gaussian of width `sigma` in radians, in place. |
| [`gaussian_smooth_u`](#gaussian_smooth_u) | `gaussian_smooth_u_f32` | Like `gaussian_smooth`, and fills `uncertainty` with exact variances. |
| [`wigner_3j`](#wigner_3j) | `wigner_3j_f32` | Gives one Wigner 3j symbol. A forbidden combination gives 0. |
| [`wigner_3j_range`](#wigner_3j_range) | `wigner_3j_range_f32` | Fills `out` with two sizes: the smallest j3 and the count of j3 values. |
| [`wigner_3j_all`](#wigner_3j_all) | `wigner_3j_all_f32` | Fills `out` with the symbols for every j3. `first` receives the smallest j3. |
| [`clebsch_gordan`](#clebsch_gordan) | `clebsch_gordan_f32` | Gives one Clebsch-Gordan coefficient. |
| [`gaunt`](#gaunt) | `gaunt_f32` | Gives the Gaunt coefficient of three spherical harmonics. |
| [`mask_coupling`](#mask_coupling) | `mask_coupling_f32` | Fills `out` with the (top+1)**2 mode-coupling matrix of a mask power spectrum `w`, row by row. |
| [`bin_matrix`](#bin_matrix) | `bin_matrix_f32` | Bins a coupling matrix by the degree `edges`. |
| [`bin_spectrum`](#bin_spectrum) | `bin_spectrum_f32` | Averages a spectrum over the degree `edges`. |
| [`decouple_work_len`](#decouple_work_len) | `decouple_work_len_f32` | Gives the work length of `decouple` as a number. |
| [`decouple`](#decouple) | `decouple_f32` | Solves the binned coupling matrix for the sky spectrum. A matrix that cannot be solved throws an input error naming `k`. |
| [`decouple_u`](#decouple_u) | `decouple_u_f32` | Like `decouple`, and fills `uncertainty` with the standard deviation of the result. |
| [`apodised_cap`](#apodised_cap) | `apodised_cap_f32` | Gives the value of the apodised cap mask at the colatitude `theta`. |
| [`apodised_cap_work_len`](#apodised_cap_work_len) | `apodised_cap_work_len_f32` | Gives the work length of `apodised_cap_spectrum` as a number. |
| [`apodised_cap_spectrum`](#apodised_cap_spectrum) | `apodised_cap_spectrum_f32` | Fills `out` with the power spectrum of an apodised cap mask. |

### `legendre_column`

**In plain words:** Fills C<out> with the normalized associated Legendre column of order C<m>.

**Call:** `legendre_column( m, cosine, out );` and `legendre_column_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | integer | none | the argument `m` | zero or more |
| `cosine` | number | none | the argument `cosine` | finite |
| `out` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
my @out = (0) x 5;
legendre_column( 0, 0.0, \@out );
printf "degree 2: %.6f\n", $out[2];
```

```text
degree 2: -0.315392
```

**Method:** The function checks the arguments and calls the C function `rm_sht_legendre_column`. The C library does the math.

### `legendre_value`

**In plain words:** Puts one normalized associated Legendre value in C<out>.

**Call:** `legendre_value( m, degree, x, out );` and `legendre_value_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | integer | none | the argument `m` | zero or more |
| `degree` | integer | none | the argument `degree` | zero or more |
| `x` | number | none | the argument `x` | finite |
| `out` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
my @out = (0);
legendre_value( 1, 3, 0.25, \@out );
printf "value: %.6f\n", $out[0];
```

```text
value: 0.215131
```

**Method:** The function checks the arguments and calls the C function `rm_sht_legendre_value`. The C library does the math.

### `gauss_legendre_rings`

**In plain words:** Fills the Gauss-Legendre nodes and weights. The length of C<cosines> sets the ring count.

**Call:** `gauss_legendre_rings( cosines, weights );` and `gauss_legendre_rings_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cosines` | array ref (filled) | none | array that the call fills | length set by the function |
| `weights` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
my @x = (0) x 2;
my @w = (0) x 2;
gauss_legendre_rings( \@x, \@w );
printf "nodes: %.6f %.6f\n", @x;
printf "weights: %.6f %.6f\n", @w;
```

```text
nodes: 0.577350 -0.577350
weights: 1.000000 1.000000
```

**Method:** The function checks the arguments and calls the C function `rm_sht_gauss_legendre_rings`. The C library does the math.

### `polar`

**In plain words:** Gives the polar form of a complex value as a hash ref with the keys

**Call:** `my $result = polar( value, variance );` and `polar_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | array ref | none | the argument `value` | [re, im] |
| `variance` | array ref | none | the argument `variance` | [re, im, covariance] |

**Result:** A hash ref with the keys `amplitude`, `amplitude_std_dev`, `phase` and `phase_std_dev`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
my $p = polar( [ 0, 2 ], [ 0, 0, 0 ] );
printf "amplitude %.6f, phase %.6f\n", $p->{amplitude}, $p->{phase};
```

```text
amplitude 2.000000, phase 1.570796
```

**Method:** The function checks the arguments and calls the C function `rm_sht_polar`. The C library does the math.

### `wigner_d`

**In plain words:** Fills C<out> with the Wigner d matrix of degree C<l>.

**Call:** `wigner_d( l, beta, out );` and `wigner_d_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | integer | none | the argument `l` | zero or more |
| `beta` | number | radian | the argument `beta` | finite |
| `out` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
my @d = (0) x 9;
wigner_d( 1, 0.0, \@d );
print join( q{ }, map { sprintf q{%.1f}, $_ } @d ), "\n";
```

```text
1.0 0.0 0.0 0.0 1.0 0.0 0.0 0.0 1.0
```

**Method:** The function checks the arguments and calls the C function `rm_sht_wigner_d`. The C library does the math.

### `rotate`

**In plain words:** Rotates the coefficients in place by the Euler angles.

**Call:** `rotate( coefficients, top, alpha, beta, gamma, scratch );` and `rotate_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `top` | integer | none | the argument `top` | zero or more |
| `alpha` | number | radian | the argument `alpha` | finite |
| `beta` | number | radian | the argument `beta` | finite |
| `gamma` | number | radian | the argument `gamma` | finite |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_rotate`. The C library does the math.

### `rotate_u`

**In plain words:** Rotates the coefficients in place and gives the covariance in C<uncertainty>.

**Call:** `rotate_u( coefficients, std_dev, top, alpha, beta, gamma, uncertainty, scratch );` and `rotate_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `std_dev` | array ref of numbers | none | the argument `std_dev` | finite values |
| `top` | integer | none | the argument `top` | zero or more |
| `alpha` | number | radian | the argument `alpha` | finite |
| `beta` | number | radian | the argument `beta` | finite |
| `gamma` | number | radian | the argument `gamma` | finite |
| `uncertainty` | array ref (filled) | none | array that the call fills | flat triples re, im, covariance |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_rotate_u`. The C library does the math.

### `power_spectrum`

**In plain words:** Fills C<out> with the power for each degree.

**Call:** `power_spectrum( coefficients, top, out );` and `power_spectrum_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref of numbers | none | the argument `coefficients` | flat pairs re, im |
| `top` | integer | none | the argument `top` | zero or more |
| `out` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
my @c = ( 1, 0, 0, 0, 0, 0 );
my @p = (0) x 2;
power_spectrum( \@c, 1, \@p );
print "power of degree 0: $p[0]\n";
```

```text
power of degree 0: 1
```

**Method:** The function checks the arguments and calls the C function `rm_sht_power_spectrum`. The C library does the math.

### `power_spectrum_u`

**In plain words:** Fills the power, its uncertainty and the noise bias for each degree.

**Call:** `power_spectrum_u( coefficients, std_dev, top, out, uncertainty, noise_bias );` and `power_spectrum_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref of numbers | none | the argument `coefficients` | flat pairs re, im |
| `std_dev` | array ref of numbers | none | the argument `std_dev` | finite values |
| `top` | integer | none | the argument `top` | zero or more |
| `out` | array ref (filled) | none | array that the call fills | length set by the function |
| `uncertainty` | array ref (filled) | none | array that the call fills | length set by the function |
| `noise_bias` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_power_spectrum_u`. The C library does the math.

### `spin_column`

**In plain words:** Fills C<out> (one value) with the spin-weighted function of order C<m> at colatitude C<theta>.

**Call:** `spin_column( spin, m, theta, out );` and `spin_column_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer | none | the argument `spin` | any whole number |
| `m` | integer | none | the argument `m` | any whole number |
| `theta` | number | radian | the argument `theta` | finite |
| `out` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_column`. The C library does the math.

### `spin_value`

**In plain words:** Returns the spin-weighted function of one degree.

**Call:** `my $value = spin_value( spin, m, degree, theta );` and `spin_value_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer | none | the argument `spin` | any whole number |
| `m` | integer | none | the argument `m` | any whole number |
| `degree` | integer | none | the argument `degree` | zero or more |
| `theta` | number | radian | the argument `theta` | finite |

**Result:** One number.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
printf "%.6f\n", spin_value( 0, 0, 2, 0.5 );
```

```text
0.413306
```

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_value`. The C library does the math.

### `equal_area_rings`

**In plain words:** Fills C<out> with three values for each of the C<4 n_side - 1> rings: the cosine of the colatitude, the pixel count and the first longitude.

**Call:** `equal_area_rings( n_side, out );` and `equal_area_rings_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_side` | integer | none | the argument `n_side` | zero or more |
| `out` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
my @r = (0) x 9;
equal_area_rings( 1, \@r );
printf "first ring cosine: %.6f\n", $r[0];
```

```text
first ring cosine: 0.666667
```

**Method:** The function checks the arguments and calls the C function `rm_sht_equal_area_rings`. The C library does the math.

### `spin_scratch_len`

**In plain words:** Returns the scratch length that the spin transforms need for C<top>.

**Call:** `my $value = spin_scratch_len( top );` and `spin_scratch_len_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | integer | none | the argument `top` | zero or more |

**Result:** One whole number.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
print spin_scratch_len(3), "\n";
```

```text
18
```

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_scratch_len`. The C library does the math.

### `equal_area_pixels`

**In plain words:** Returns the pixel count C<12 n_side**2> of the equal-area grid.

**Call:** `my $value = equal_area_pixels( n_side );` and `equal_area_pixels_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_side` | integer | none | the argument `n_side` | zero or more |

**Result:** One whole number.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
print equal_area_pixels(2), "\n";
```

```text
48
```

**Method:** The function checks the arguments and calls the C function `rm_sht_equal_area_pixels`. The C library does the math.

### `spin_coefficient_index`

**In plain words:** Returns the index of degree C<l> and signed order C<m> in a spin coefficient array.

**Call:** `my $value = spin_coefficient_index( top, l, m );` and `spin_coefficient_index_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | integer | none | the argument `top` | zero or more |
| `l` | integer | none | the argument `l` | zero or more |
| `m` | integer | none | the argument `m` | any whole number |

**Result:** One whole number.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
print spin_coefficient_index( 3, 2, 1 ), "\n";
```

```text
11
```

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_coefficient_index`. The C library does the math.

### `spin_synthesis`

**In plain words:** Fills the complex C<map> of the equal-area grid from the coefficients.

**Call:** `spin_synthesis( spin, coefficients, top, n_side, map, scratch );` and `spin_synthesis_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer | none | the argument `spin` | any whole number |
| `coefficients` | array ref of numbers | none | the argument `coefficients` | flat pairs re, im |
| `top` | integer | none | the argument `top` | zero or more |
| `n_side` | integer | none | the argument `n_side` | zero or more |
| `map` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_synthesis`. The C library does the math.

### `spin_analysis`

**In plain words:** Fills the coefficients from the complex C<map> of the equal-area grid.

**Call:** `spin_analysis( spin, map, n_side, top, coefficients, scratch );` and `spin_analysis_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer | none | the argument `spin` | any whole number |
| `map` | array ref of numbers | none | the argument `map` | flat pairs re, im |
| `n_side` | integer | none | the argument `n_side` | zero or more |
| `top` | integer | none | the argument `top` | zero or more |
| `coefficients` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_analysis`. The C library does the math.

### `spin_analysis_refined`

**In plain words:** Analyzes like C<spin_analysis> and repeats on the residual. C<buffers> is a hash ref with the array refs C<residual>, C<delta> and C<scratch>.

**Call:** `spin_analysis_refined( spin, map, n_side, top, iterations, coefficients, buffers );` and `spin_analysis_refined_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer | none | the argument `spin` | any whole number |
| `map` | array ref of numbers | none | the argument `map` | flat pairs re, im |
| `n_side` | integer | none | the argument `n_side` | zero or more |
| `top` | integer | none | the argument `top` | zero or more |
| `iterations` | integer | none | the argument `iterations` | zero or more |
| `coefficients` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `buffers` | hash ref | none | the argument `buffers` | keys residual, delta, scratch |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_analysis_refined`. The C library does the math.

### `spin_synthesis_u`

**In plain words:** Synthesizes the map and gives its complex variance triples in C<variance>.

**Call:** `spin_synthesis_u( spin, coefficients, std_dev, top, n_side, map, variance, scratch );` and `spin_synthesis_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer | none | the argument `spin` | any whole number |
| `coefficients` | array ref of numbers | none | the argument `coefficients` | flat pairs re, im |
| `std_dev` | array ref of numbers | none | the argument `std_dev` | finite values |
| `top` | integer | none | the argument `top` | zero or more |
| `n_side` | integer | none | the argument `n_side` | zero or more |
| `map` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `variance` | array ref (filled) | none | array that the call fills | flat triples re, im, covariance |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_synthesis_u`. The C library does the math.

### `spin_analysis_u`

**In plain words:** Analyzes the map and gives the complex variance triples of the coefficients in C<variance>.

**Call:** `spin_analysis_u( spin, map, std_dev, n_side, top, coefficients, variance, scratch );` and `spin_analysis_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spin` | integer | none | the argument `spin` | any whole number |
| `map` | array ref of numbers | none | the argument `map` | flat pairs re, im |
| `std_dev` | array ref of numbers | none | the argument `std_dev` | finite values |
| `n_side` | integer | none | the argument `n_side` | zero or more |
| `top` | integer | none | the argument `top` | zero or more |
| `coefficients` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `variance` | array ref (filled) | none | array that the call fills | flat triples re, im, covariance |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_spin_analysis_u`. The C library does the math.

### `ring_weights`

**In plain words:** Fills the ring cosines and weights. C<rings> is C<[kind, count]>: kind 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy.

**Call:** `ring_weights( rings, cosines, weights );` and `ring_weights_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rings` | array ref | none | the argument `rings` | [kind, count, longitudes] |
| `cosines` | array ref (filled) | none | array that the call fills | length set by the function |
| `weights` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_ring_weights`. The C library does the math.

### `coefficient_index`

**In plain words:** Returns the index of degree C<l> and order C<m> in a real coefficient array.

**Call:** `my $value = coefficient_index( top, l, m );` and `coefficient_index_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | integer | none | the argument `top` | zero or more |
| `l` | integer | none | the argument `l` | zero or more |
| `m` | integer | none | the argument `m` | zero or more |

**Result:** One whole number.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
print coefficient_index( 2, 2, 1 ), "\n";
```

```text
4
```

**Method:** The function checks the arguments and calls the C function `rm_sht_coefficient_index`. The C library does the math.

### `synthesis_at`

**In plain words:** Returns the value of the real map at one point.

**Call:** `my $value = synthesis_at( coefficients, top, longitude, cosine );` and `synthesis_at_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref of numbers | none | the argument `coefficients` | flat pairs re, im |
| `top` | integer | none | the argument `top` | zero or more |
| `longitude` | number | radian | the argument `longitude` | finite |
| `cosine` | number | none | the argument `cosine` | finite |

**Result:** One number.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:**

```perl
my @c = ( 1, 0 );
printf "%.6f\n", synthesis_at( \@c, 0, 0.0, 0.5 );
```

```text
0.282095
```

**Method:** The function checks the arguments and calls the C function `rm_sht_synthesis_at`. The C library does the math.

### `synthesis`

**In plain words:** Fills the real C<map> from the coefficients. C<grid> is C<[kind, count, longitudes]>.

**Call:** `synthesis( coefficients, top, grid, map, scratch );` and `synthesis_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref of numbers | none | the argument `coefficients` | flat pairs re, im |
| `top` | integer | none | the argument `top` | zero or more |
| `grid` | array ref | none | the argument `grid` | [kind, count, longitudes] |
| `map` | array ref (filled) | none | array that the call fills | length set by the function |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_synthesis`. The C library does the math.

### `analysis`

**In plain words:** Fills the coefficients from the real C<map>.

**Call:** `analysis( map, grid, top, coefficients, scratch );` and `analysis_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `map` | array ref of numbers | none | the argument `map` | finite values |
| `grid` | array ref | none | the argument `grid` | [kind, count, longitudes] |
| `top` | integer | none | the argument `top` | zero or more |
| `coefficients` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_analysis`. The C library does the math.

### `synthesis_u`

**In plain words:** Synthesizes the map and gives its standard uncertainty in C<uncertainty>.

**Call:** `synthesis_u( coefficients, std_dev, top, grid, map, uncertainty, scratch );` and `synthesis_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref of numbers | none | the argument `coefficients` | flat pairs re, im |
| `std_dev` | array ref of numbers | none | the argument `std_dev` | finite values |
| `top` | integer | none | the argument `top` | zero or more |
| `grid` | array ref | none | the argument `grid` | [kind, count, longitudes] |
| `map` | array ref (filled) | none | array that the call fills | length set by the function |
| `uncertainty` | array ref (filled) | none | array that the call fills | length set by the function |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_synthesis_u`. The C library does the math.

### `analysis_u`

**In plain words:** Analyzes the map and gives the complex variance triples of the coefficients in C<variance>.

**Call:** `analysis_u( map, std_dev, grid, top, coefficients, variance, scratch );` and `analysis_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `map` | array ref of numbers | none | the argument `map` | finite values |
| `std_dev` | array ref of numbers | none | the argument `std_dev` | finite values |
| `grid` | array ref | none | the argument `grid` | [kind, count, longitudes] |
| `top` | integer | none | the argument `top` | zero or more |
| `coefficients` | array ref (filled) | none | array that the call fills | flat pairs re, im |
| `variance` | array ref (filled) | none | array that the call fills | flat triples re, im, covariance |
| `scratch` | array ref (filled) | none | array that the call fills | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Use the same pattern as the other functions: make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script.

**Method:** The function checks the arguments and calls the C function `rm_sht_analysis_u`. The C library does the math.

### `vector_work_len`

**In plain words:** Gives the complex work length of the vector functions as a number.

**Call:** `my $value = vector_work_len( top, n_side );` and `vector_work_len_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `n_side` | integer | see the C API page | the argument `n_side` | zero or more |

**Result:** One number: the value that the function returns.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_vector_work_len`. The C library does the math.

### `vector_synthesis`

**In plain words:** Fills `north` and `east` with the wind map of the gradient and curl coefficients. `radius` is the sphere radius in any length unit. `work` and `scratch` are caller buffers.

**Call:** `vector_synthesis( gradient, curl, top, radius, n_side, north, east, work, scratch );` and `vector_synthesis_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gradient` | array ref | see the C API page | the argument `gradient` | flat re, im pairs |
| `curl` | array ref | see the C API page | the argument `curl` | flat re, im pairs |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `n_side` | integer | see the C API page | the argument `n_side` | zero or more |
| `north` | array ref (filled) | see the C API page | the argument `north` | length set by the function |
| `east` | array ref (filled) | see the C API page | the argument `east` | length set by the function |
| `work` | array ref (filled) | see the C API page | the argument `work` | flat re, im pairs; used as input too |
| `scratch` | array ref (filled) | see the C API page | the argument `scratch` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_vector_synthesis`. The C library does the math.

### `gradient_field`

**In plain words:** Fills `north` and `east` with the gradient of a scalar field.

**Call:** `gradient_field( coefficients, top, radius, n_side, north, east, work, scratch );` and `gradient_field_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref | see the C API page | the argument `coefficients` | flat re, im pairs |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `n_side` | integer | see the C API page | the argument `n_side` | zero or more |
| `north` | array ref (filled) | see the C API page | the argument `north` | length set by the function |
| `east` | array ref (filled) | see the C API page | the argument `east` | length set by the function |
| `work` | array ref (filled) | see the C API page | the argument `work` | flat re, im pairs; used as input too |
| `scratch` | array ref (filled) | see the C API page | the argument `scratch` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_gradient_field`. The C library does the math.

### `vector_analysis`

**In plain words:** Fills `gradient` and `curl` with the coefficients of a wind map. `iterations` sets the refinement count.

**Call:** `vector_analysis( north, east, n_side, top, radius, iterations, gradient, curl, work, scratch );` and `vector_analysis_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | array ref | see the C API page | the argument `north` | real numbers |
| `east` | array ref | see the C API page | the argument `east` | real numbers |
| `n_side` | integer | see the C API page | the argument `n_side` | zero or more |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `iterations` | integer | see the C API page | the argument `iterations` | zero or more |
| `gradient` | array ref (filled) | see the C API page | the argument `gradient` | flat re, im pairs; used as input too |
| `curl` | array ref (filled) | see the C API page | the argument `curl` | flat re, im pairs; used as input too |
| `work` | array ref (filled) | see the C API page | the argument `work` | flat re, im pairs; used as input too |
| `scratch` | array ref (filled) | see the C API page | the argument `scratch` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_vector_analysis`. The C library does the math.

### `divergence`

**In plain words:** Fills `out` with the coefficients of the divergence of a wind map.

**Call:** `divergence( north, east, n_side, top, radius, iterations, out, work, scratch );` and `divergence_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | array ref | see the C API page | the argument `north` | real numbers |
| `east` | array ref | see the C API page | the argument `east` | real numbers |
| `n_side` | integer | see the C API page | the argument `n_side` | zero or more |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `iterations` | integer | see the C API page | the argument `iterations` | zero or more |
| `out` | array ref (filled) | see the C API page | the argument `out` | flat re, im pairs; used as input too |
| `work` | array ref (filled) | see the C API page | the argument `work` | flat re, im pairs; used as input too |
| `scratch` | array ref (filled) | see the C API page | the argument `scratch` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_divergence`. The C library does the math.

### `vertical_curl`

**In plain words:** Fills `out` with the coefficients of the vertical curl of a wind map.

**Call:** `vertical_curl( north, east, n_side, top, radius, iterations, out, work, scratch );` and `vertical_curl_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `north` | array ref | see the C API page | the argument `north` | real numbers |
| `east` | array ref | see the C API page | the argument `east` | real numbers |
| `n_side` | integer | see the C API page | the argument `n_side` | zero or more |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `iterations` | integer | see the C API page | the argument `iterations` | zero or more |
| `out` | array ref (filled) | see the C API page | the argument `out` | flat re, im pairs; used as input too |
| `work` | array ref (filled) | see the C API page | the argument `work` | flat re, im pairs; used as input too |
| `scratch` | array ref (filled) | see the C API page | the argument `scratch` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_vertical_curl`. The C library does the math.

### `laplacian`

**In plain words:** Multiplies each coefficient by the Laplace eigenvalue, in place.

**Call:** `laplacian( coefficients, top, radius );` and `laplacian_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref (filled) | see the C API page | the argument `coefficients` | flat re, im pairs; used as input too |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_laplacian`. The C library does the math.

### `laplacian_u`

**In plain words:** Like `laplacian`, and fills `uncertainty` with exact variances.

**Call:** `laplacian_u( coefficients, std_dev, top, radius, uncertainty );` and `laplacian_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref (filled) | see the C API page | the argument `coefficients` | flat re, im pairs; used as input too |
| `std_dev` | array ref | see the C API page | the argument `std_dev` | real numbers |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `uncertainty` | array ref (filled) | see the C API page | the argument `uncertainty` | flat re, im, covariance triples |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_laplacian_u`. The C library does the math.

### `inverse_laplacian`

**In plain words:** Divides each coefficient by the Laplace eigenvalue, in place. Degree 0 becomes zero.

**Call:** `inverse_laplacian( coefficients, top, radius );` and `inverse_laplacian_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref (filled) | see the C API page | the argument `coefficients` | flat re, im pairs; used as input too |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_inverse_laplacian`. The C library does the math.

### `inverse_laplacian_u`

**In plain words:** Like `inverse_laplacian`, and fills `uncertainty` with exact variances.

**Call:** `inverse_laplacian_u( coefficients, std_dev, top, radius, uncertainty );` and `inverse_laplacian_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref (filled) | see the C API page | the argument `coefficients` | flat re, im pairs; used as input too |
| `std_dev` | array ref | see the C API page | the argument `std_dev` | real numbers |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `uncertainty` | array ref (filled) | see the C API page | the argument `uncertainty` | flat re, im, covariance triples |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_inverse_laplacian_u`. The C library does the math.

### `gaussian_smooth`

**In plain words:** Smooths the coefficients with a Gaussian of width `sigma` in radians, in place.

**Call:** `gaussian_smooth( coefficients, top, radius, sigma );` and `gaussian_smooth_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref (filled) | see the C API page | the argument `coefficients` | flat re, im pairs; used as input too |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `sigma` | number | see the C API page | the argument `sigma` | finite |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_gaussian_smooth`. The C library does the math.

### `gaussian_smooth_u`

**In plain words:** Like `gaussian_smooth`, and fills `uncertainty` with exact variances.

**Call:** `gaussian_smooth_u( coefficients, std_dev, top, radius, sigma, uncertainty );` and `gaussian_smooth_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coefficients` | array ref (filled) | see the C API page | the argument `coefficients` | flat re, im pairs; used as input too |
| `std_dev` | array ref | see the C API page | the argument `std_dev` | real numbers |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `sigma` | number | see the C API page | the argument `sigma` | finite |
| `uncertainty` | array ref (filled) | see the C API page | the argument `uncertainty` | flat re, im, covariance triples |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_gaussian_smooth_u`. The C library does the math.

### `wigner_3j`

**In plain words:** Gives one Wigner 3j symbol. A forbidden combination gives 0.

**Call:** `my $value = wigner_3j( j1, j2, j3, m1, m2, m3 );` and `wigner_3j_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | integer | see the C API page | the argument `j1` | zero or more |
| `j2` | integer | see the C API page | the argument `j2` | zero or more |
| `j3` | integer | see the C API page | the argument `j3` | zero or more |
| `m1` | integer | see the C API page | the argument `m1` | whole number, may be negative |
| `m2` | integer | see the C API page | the argument `m2` | whole number, may be negative |
| `m3` | integer | see the C API page | the argument `m3` | whole number, may be negative |

**Result:** One number: the value that the function returns.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_wigner_3j`. The C library does the math.

### `wigner_3j_range`

**In plain words:** Fills `out` with two sizes: the smallest j3 and the count of j3 values.

**Call:** `wigner_3j_range( j1, j2, m1, m2, out );` and `wigner_3j_range_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | integer | see the C API page | the argument `j1` | zero or more |
| `j2` | integer | see the C API page | the argument `j2` | zero or more |
| `m1` | integer | see the C API page | the argument `m1` | whole number, may be negative |
| `m2` | integer | see the C API page | the argument `m2` | whole number, may be negative |
| `out` | array ref (filled) | see the C API page | the argument `out` | whole numbers |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_wigner_3j_range`. The C library does the math.

### `wigner_3j_all`

**In plain words:** Fills `out` with the symbols for every j3. `first` receives the smallest j3.

**Call:** `wigner_3j_all( j1, j2, m1, m2, out, first );` and `wigner_3j_all_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | integer | see the C API page | the argument `j1` | zero or more |
| `j2` | integer | see the C API page | the argument `j2` | zero or more |
| `m1` | integer | see the C API page | the argument `m1` | whole number, may be negative |
| `m2` | integer | see the C API page | the argument `m2` | whole number, may be negative |
| `out` | array ref (filled) | see the C API page | the argument `out` | length set by the function |
| `first` | array ref (filled) | see the C API page | the argument `first` | whole numbers |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_wigner_3j_all`. The C library does the math.

### `clebsch_gordan`

**In plain words:** Gives one Clebsch-Gordan coefficient.

**Call:** `my $value = clebsch_gordan( j1, m1, j2, m2, j, m );` and `clebsch_gordan_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `j1` | integer | see the C API page | the argument `j1` | zero or more |
| `m1` | integer | see the C API page | the argument `m1` | whole number, may be negative |
| `j2` | integer | see the C API page | the argument `j2` | zero or more |
| `m2` | integer | see the C API page | the argument `m2` | whole number, may be negative |
| `j` | integer | see the C API page | the argument `j` | zero or more |
| `m` | integer | see the C API page | the argument `m` | whole number, may be negative |

**Result:** One number: the value that the function returns.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_clebsch_gordan`. The C library does the math.

### `gaunt`

**In plain words:** Gives the Gaunt coefficient of three spherical harmonics.

**Call:** `my $value = gaunt( l1, l2, l3, m1, m2, m3 );` and `gaunt_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l1` | integer | see the C API page | the argument `l1` | zero or more |
| `l2` | integer | see the C API page | the argument `l2` | zero or more |
| `l3` | integer | see the C API page | the argument `l3` | zero or more |
| `m1` | integer | see the C API page | the argument `m1` | whole number, may be negative |
| `m2` | integer | see the C API page | the argument `m2` | whole number, may be negative |
| `m3` | integer | see the C API page | the argument `m3` | whole number, may be negative |

**Result:** One number: the value that the function returns.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_gaunt`. The C library does the math.

### `mask_coupling`

**In plain words:** Fills `out` with the (top+1)**2 mode-coupling matrix of a mask power spectrum `w`, row by row.

**Call:** `mask_coupling( w, top, out );` and `mask_coupling_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | array ref | see the C API page | the argument `w` | real numbers |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `out` | array ref (filled) | see the C API page | the argument `out` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_mask_coupling`. The C library does the math.

### `bin_matrix`

**In plain words:** Bins a coupling matrix by the degree `edges`.

**Call:** `bin_matrix( m, top, edges, out );` and `bin_matrix_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | array ref | see the C API page | the argument `m` | real numbers |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `edges` | array ref | see the C API page | the argument `edges` | whole numbers, rising |
| `out` | array ref (filled) | see the C API page | the argument `out` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_bin_matrix`. The C library does the math.

### `bin_spectrum`

**In plain words:** Averages a spectrum over the degree `edges`.

**Call:** `bin_spectrum( c, edges, out );` and `bin_spectrum_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | array ref | see the C API page | the argument `c` | real numbers |
| `edges` | array ref | see the C API page | the argument `edges` | whole numbers, rising |
| `out` | array ref (filled) | see the C API page | the argument `out` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_bin_spectrum`. The C library does the math.

### `decouple_work_len`

**In plain words:** Gives the work length of `decouple` as a number.

**Call:** `my $value = decouple_work_len( n );` and `decouple_work_len_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | see the C API page | the argument `n` | zero or more |

**Result:** One number: the value that the function returns.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_decouple_work_len`. The C library does the math.

### `decouple`

**In plain words:** Solves the binned coupling matrix for the sky spectrum. A matrix that cannot be solved throws an input error naming `k`.

**Call:** `decouple( k, n, c, work, out );` and `decouple_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | array ref | see the C API page | the argument `k` | real numbers |
| `n` | integer | see the C API page | the argument `n` | zero or more |
| `c` | array ref | see the C API page | the argument `c` | real numbers |
| `work` | array ref (filled) | see the C API page | the argument `work` | double numbers in both precisions |
| `out` | array ref (filled) | see the C API page | the argument `out` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_decouple`. The C library does the math.

### `decouple_u`

**In plain words:** Like `decouple`, and fills `uncertainty` with the standard deviation of the result.

**Call:** `decouple_u( k, n, c, std_dev, work, out, uncertainty );` and `decouple_u_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | array ref | see the C API page | the argument `k` | real numbers |
| `n` | integer | see the C API page | the argument `n` | zero or more |
| `c` | array ref | see the C API page | the argument `c` | real numbers |
| `std_dev` | array ref | see the C API page | the argument `std_dev` | real numbers |
| `work` | array ref (filled) | see the C API page | the argument `work` | double numbers in both precisions |
| `out` | array ref (filled) | see the C API page | the argument `out` | length set by the function |
| `uncertainty` | array ref (filled) | see the C API page | the argument `uncertainty` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_decouple_u`. The C library does the math.

### `apodised_cap`

**In plain words:** Gives the value of the apodised cap mask at the colatitude `theta`.

**Call:** `my $value = apodised_cap( theta, radius, width );` and `apodised_cap_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `theta` | number | see the C API page | the argument `theta` | finite |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `width` | number | see the C API page | the argument `width` | finite |

**Result:** One number: the value that the function returns.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_apodised_cap`. The C library does the math.

### `apodised_cap_work_len`

**In plain words:** Gives the work length of `apodised_cap_spectrum` as a number.

**Call:** `my $value = apodised_cap_work_len( top );` and `apodised_cap_work_len_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `top` | integer | see the C API page | the argument `top` | zero or more |

**Result:** One number: the value that the function returns.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_apodised_cap_work_len`. The C library does the math.

### `apodised_cap_spectrum`

**In plain words:** Fills `out` with the power spectrum of an apodised cap mask.

**Call:** `apodised_cap_spectrum( radius, width, top, work, out );` and `apodised_cap_spectrum_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `radius` | number | see the C API page | the argument `radius` | finite |
| `width` | number | see the C API page | the argument `width` | finite |
| `top` | integer | see the C API page | the argument `top` | zero or more |
| `work` | array ref (filled) | see the C API page | the argument `work` | double numbers in both precisions |
| `out` | array ref (filled) | see the C API page | the argument `out` | length set by the function |

**Result:** The number 1. The output arrays hold the answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | A value is not finite or is out of range. | Read the field name in the message and give a valid value. |
| `Math::RiceMath::Sht::Error::Length` | An array has the wrong length. | Make the array the length that the message shows. |
| `Math::RiceMath::Sht::Error::Overflow` | A size does not fit. | Use smaller sizes. |
| Carp error | The call has the wrong number of arguments. | Give exactly the arguments of the table. |

**Example:** Make the arrays with the lengths in the Inputs table, call the function, then read the arrays. See [Quick start](#quick-start) for a complete script that calls `wigner_3j`, `vector_work_len` and `laplacian`.

**Method:** The function checks the arguments and calls the C function `rm_sht_apodised_cap_spectrum`. The C library does the math.

## Errors

A refused input dies with an object of class `Math::RiceMath::Sht::Error` or one of its subclasses. Test the kind with `->isa`.

| Class | C status | Meaning |
| --- | --- | --- |
| `Math::RiceMath::Sht::Error::Invalid` | 1 | An input value is not valid. |
| `Math::RiceMath::Sht::Error::Length` | 2 | An array has the wrong length. |
| `Math::RiceMath::Sht::Error::Overflow` | 3 | A size does not fit. |
| `Math::RiceMath::Sht::Error::Null` | 4 | A pointer was null. |
| `Math::RiceMath::Sht::Error::Internal` | 5 | An unexpected C status. |
| `Math::RiceMath::Sht::Error::LibraryNotFound` | none | The C library was not found. |

The methods are `status`, `kind`, `field`, `reason`, `position`, `numbers`, `kind_name` and `message`. The object prints as its message.

## Number types

A function without a suffix uses `double`. A function with the suffix `_f32` uses `float`. Perl numbers are converted for the call.

## Accuracy

The C library gives the same bits as the Rust core. The Perl tests replay every fixture row and compare the bits, the status codes and the detail fields.

## Release notes

The binding has the version of the Rust crate. It is not on CPAN.

## Help

Read the POD of the module (`perldoc perl/lib/Math/RiceMath/Sht.pm`). For other questions, see https://justanyone.com.

## Technical notes

- The module binds the C library with FFI::Platypus, its only runtime dependency.
- The gate checks the Perl files with `perl -c`, `podchecker`, `perlcritic` (severity 3, `perl/.perlcriticrc`) and `perltidy` (`perl/.perltidyrc`), then runs `prove -I perl/lib -r perl/t`.
- A lint exception is written as `## no critic (Policy::Name) -- reason`.
- The test `perl/t/20-docs.t` keeps this page equal to the example. The test `perl/t/21-dist.t` runs `perl Makefile.PL`, `make distcheck` and `make dist` in a temporary copy.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
