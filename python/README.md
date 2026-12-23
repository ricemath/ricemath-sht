# pyrmathsht

Python 3.10 or later can call the ricemath-sht C library with this package.
It provides spherical harmonic transforms, ring weights, rotations, spin
transforms, angular power and uncertainty propagation. It has no Python dependency.
The licence is MIT OR Apache-2.0. Both licence texts are in the wheel.

## Install

From this repository, run:

```sh
python3 -m pip install --no-build-isolation --no-deps ./python
```

The source build needs Rust, Cargo and the locked libm crate in the local cache.
It builds offline. No package is downloaded. The wheel contains the native C
library. A wheel can be installed without Rust on the same platform:

```sh
python3 -m pip install --no-index --no-deps path/to/pyrmathsht-VERSION-PLATFORM.whl
```

To build a wheel without pip, use the backend from python/:

```sh
cd python
python3 -c 'import build_backend; print(build_backend.build_wheel("."))'
```

This row does not publish the package.

## Example

```python
import pyrmathsht as sht

print(sht.coefficient_index(top=2, l=2, m=1))
print(sht.synthesis([1 + 0j], top=0, grid=sht.Grid("gauss_legendre", 1, 1)))
```

Output:

```text
4
[0.28209479177387814]
```

## Values and units

Calculations use Rust f64. Functions return Python numbers and lists.
The package owns the buffers. It does not change input lists.
Angles are radians. Ring cosines and quadrature weights are dimensionless.
Real-map coefficients have nonnegative order, stored order first, then degree.
Order-zero coefficients must be real. Spin coefficients include signed orders.
Use the index functions to locate coefficients. Map values are ring first,
then longitude. Wigner matrices are flat, row first.
`Grid(rings, count, longitudes=0)` selects a ring family. The family names are
`gauss_legendre`, `clenshaw_curtis`, `fejer`, and `driscoll_healy`.
The zero default for longitudes is useful only for `ring_weights`.

## Uncertainty

The six sample functions accept `std_dev=None`. With no deviation, each function
returns the value list. With deviations, it returns a list of result lists.
Use one finite, nonnegative number for all input parts, or a list with one per
real sample. For complex input, use real and imaginary deviations interleaved.
The errors of different samples and of their real and imaginary parts are independent.
Order-zero imaginary uncertainties have no effect for real-map coefficients.

Linear transforms give exact variances. A real output has standard uncertainty
in the output unit. A complex output has `[var_real, var_imag, covariance]`
in squared output units. `polar` converts that triple to amplitude and phase
uncertainties by first derivatives. It rejects a value that is zero within its
uncertainty. `power_spectrum` uses first derivatives for uncertainty and gives
exact additive noise bias. It does not include cosmic variance.
The value part has the same bits with and without deviations. Zero deviations
give zero uncertainty. Each `_u` alias requires `std_dev` and follows Rust's
argument order. The optional form is the usual Python interface.

## Errors

`ShtError` is a `ValueError`. Read `kind`, `name`, and `reason`:

```python
try:
    sht.legendre_value(m=5, degree=3, x=0.5)
except sht.ShtError as error:
    print(error.kind, error.name, error.reason)
```

`name` is the rejected Rust argument. `kind` is `invalid`, `length`,
`overflow`, `null`, or `internal`. `ShtOverflowError` is also an `OverflowError`.
Unsupported counts and degrees fail before large output buffers are allocated.

## Functions

Every function has type hints and a tested example in its docstring.
Counts replace caller-supplied output buffers. Work buffers are private.
There are no `next_` functions in this Rust crate.

| Function | Result |
|---|---|
| `gauss_legendre_rings(count)` | `[cosines, weights]` |
| `ring_weights(rings)` | `[cosines, weights]` for a `Grid` |
| `legendre_column(m, cosine, count)` | Values at degrees m through m+count-1 |
| `legendre_value(m, degree, x)` | One normalized Legendre value |
| `coefficient_index(top, l, m)` | Integer real-map coefficient index |
| `grid_scratch_len(grid, top)` | Integer work-slot count |
| `synthesis_at(coefficients, top, longitude, cosine)` | One real sample |
| `synthesis(coefficients, top, grid, std_dev=None)` | Map, or `[map, uncertainty]` |
| `analysis(map, grid, top, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `wigner_d(l, beta)` | Flat dimensionless Wigner matrix |
| `rotate(coefficients, top, alpha, beta, gamma, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `power_spectrum(coefficients, top, std_dev=None)` | Power, or `[power, uncertainty, noise_bias]` |
| `spin_column(spin, m, theta, count)` | Spin values from degree max(abs(m), abs(spin)) |
| `spin_value(spin, m, degree, theta)` | One spin value without longitude |
| `equal_area_rings(n_side)` | Flat triples: cosine, pixel count, first longitude |
| `equal_area_pixels(n_side)` | Integer pixel count |
| `spin_scratch_len(top)` | Integer work-slot count |
| `spin_coefficient_index(top, l, m)` | Integer signed-order coefficient index |
| `spin_synthesis(spin, coefficients, top, n_side, std_dev=None)` | Complex map, or `[map, variance]` |
| `spin_analysis(spin, map, n_side, top, std_dev=None)` | Coefficients, or `[coefficients, variance]` |
| `spin_analysis_refined(spin, map, n_side, top, iterations)` | Coefficients after residual correction |
| `polar(value, variance)` | `[amplitude, amplitude_std_dev, phase, phase_std_dev]` |
| `synthesis_u(coefficients, std_dev, top, grid)` | Required-deviation alias |
| `analysis_u(map, std_dev, grid, top)` | Required-deviation alias |
| `rotate_u(coefficients, std_dev, top, alpha, beta, gamma)` | Required-deviation alias |
| `power_spectrum_u(coefficients, std_dev, top)` | Required-deviation alias |
| `spin_synthesis_u(spin, coefficients, std_dev, top, n_side)` | Required-deviation alias |
| `spin_analysis_u(spin, map, std_dev, n_side, top)` | Required-deviation alias |

`MAX_DEGREE` is 16384. It limits Legendre functions, scalar transforms,
scalar coefficient indices, grid work sizes and power spectra.
Spin functions have a degree limit of 4096. Rotation and Wigner degree limits
are 1024. These limits also apply to the uncertainty forms.
`spin_scratch_len` computes a work size without a degree limit.
Map and coefficient units agree. Power has squared coefficient units.
`power_spectrum` uncertainty and noise bias also have squared coefficient units.
The spin range is -2 through 2. `n_side` is from 1 through 4096.

## Check

Run `tools/gate.sh` from the repository. It builds the wheel offline and tests
its contents in an isolated directory. Tests replay the generated fixtures on
four threads, check all public functions, and compare uncertainty bits with
the C exports. They also compare exact variance with a direct kernel sum.
No fixture is edited by these checks.
