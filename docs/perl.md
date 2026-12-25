# ricemath-sht for Perl

**Languages:** Perl | [Rust, C and other languages](../README.md) | [C API](c-api.md)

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

https://justanyone.com

<!-- user-page -->
