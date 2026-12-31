# ricemath-sht for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

This library does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also rotates coefficients, computes the power at each degree,
and carries the uncertainty of your samples through each step. It is the package
`@ricemath/sht`. It runs the Rust library as WebAssembly. It has no dependency and
works in Node.js and in a browser. It has types for TypeScript.

## Install

Until then, build it from the source. You need Rust with the target `wasm32-unknown-unknown`.
In a copy of this repository, run:

```text
bash wasm/build-npm.sh
```

The script builds `ricemath-sht-wasm` and writes `wasm/js/ricemath_sht.wasm`. The folder `wasm/js` is the package.

When the package is on npm, this command installs it:

```text
npm install @ricemath/sht
```

## Example

```js
import { readFileSync } from 'node:fs';
import * as sht from '@ricemath/sht';

sht.initSync(readFileSync(new URL(import.meta.resolve('@ricemath/sht/ricemath_sht.wasm'))));
console.log('index=' + sht.coefficientIndex(2, 2, 1));
console.log('power=' + sht.powerSpectrum([1.0625, 0.0], 0)[0]);
```

Output:

```text
index=4
power=1.12890625
```

In a browser, call `await sht.init()`. It loads `ricemath_sht.wasm` from the folder of the module.

## Number types

The plain functions use JavaScript `number` values (double precision).
For example, `apodisedCap(0.75, 1, 0.5)` returns `0.5`.

The suffix `F32` rounds each real input with `Math.fround` before the call.
It rounds each real result too. For example, `apodisedCapF32(0.75, 1, 0.5)` returns `0.5`.
Real result arrays are `Float32Array` values. Counts, degrees and grids keep their present types.
The computation uses the plain function between these two conversions.
An input above the single precision range becomes infinity. The plain function then applies its error rules.

The suffix `Ratio` accepts a `bigint` or `{ num, den }` for each scalar real input.
Both parts must be `bigint` values in the signed 64-bit range.
You can mix these two input forms in one call.
For example, `apodisedCapRatio({ num: 3n, den: 4n }, 1n, { num: 1n, den: 2n })` returns `0.5`.
The denominator must not be zero. An integral quotient must fit exactly in a `number`.
Thus `9007199254740993n` (2^53 + 1) throws `ShtError`.
A nonintegral ratio rounds once to double precision, with ties to even.
All ratio forms in the current register have rounded results. Their results keep the plain function's type.
The exported `Ratio` type is `{ num: bigint; den: bigint }` for an exact result when a future register provides one.

Number forms do not take the optional uncertainty argument. Use the plain function with `stdDev` for uncertainties.
Real input arrays in a `Ratio` call keep their present `number` elements.
For example, a radius can be a ratio while coefficients remain a real buffer.
Complex values, grids and structures keep their present binding rules. The Rust library adds no allocation.

These forms follow the [number-form register](../../docs/number-forms.tsv).
The functions below have no form for the stated reason:

| Missing form | Functions | Reason |
| --- | --- | --- |
| F32 and Ratio | `decoupleWorkLen`, `apodisedCapWorkLen`, `spinScratchLen`, `equalAreaPixels`, `spinCoefficientIndex`, `coefficientIndex`, `vectorWorkLen`, `wigner3jRange`, `gridScratchLen` | Integer counts and indices have no real input or result in the register. |
| Ratio | `gaussLegendreRings`, `ringWeights`, `equalAreaRings`, `wigner3jAll`, `wigner3j`, `clebschGordan`, `gaunt` | No scalar real input. |
| Ratio | `legendreColumn`, `maskCoupling`, `binMatrix`, `binSpectrum`, `decouple`, `apodisedCapSpectrum`, `wignerD`, `rotate`, `spinColumn`, `vectorSynthesis`, `gradientField`, `analysis` | The register omits the ratio and integer adapters for these buffer APIs. |
| Ratio | `powerSpectrum`, `spinSynthesis`, `spinAnalysis`, `spinAnalysisRefined`, `synthesis`, `polar` | The register omits ratio inputs for these complex buffers or structures. |
| F32 and Ratio | `init`, `initSync`, `memoryBytes` | These functions manage the module, not mathematical values. |

`wasm/tests/number_forms.mjs` checks every available form. The generator's `--check` rejects stale files.
The [method page](../../docs/methods/wasm-number-forms.md) describes the conversions.

## Errors

A bad argument throws a `ShtError`. It has three fields:

- `kind`: `invalid`, `length`, `overflow`, `null` or `internal`.
- `argument`: the name of the argument, for example `degree`.
- `reason`: a short text.

```js
try {
  sht.legendreValue(5, 3, 0.5);
} catch (e) {
  console.log(e.kind, e.argument, e.reason);
}
```

Output:

```text
invalid degree must not be below m
```

## Rules for all functions

- Angles are in radians. A cosine is the cosine of the colatitude.
- A count or a degree is a whole number. It is a `number` or a `bigint`.
- Complex numbers are in one flat array: re, im, re, im, and so on.
- Coefficients are in the order of `coefficientIndex`: order `m` first, then degree `l`. Order zero must be real.
- A function takes an array or a typed array. It returns a `Float64Array`.
- A grid is `{ rings, count, longitudes }`. `rings` is `gauss-legendre`, `clenshaw-curtis`, `fejer` or `driscoll-healy`.
- The option `stdDev` is one uncertainty for each sample, or one for all. With it, the function returns an object with the uncertainty too.

## Functions

| Function | Inputs | Result |
| --- | --- | --- |
| `initSync(source)`, `init(source?)` | the wasm bytes or module | nothing. Call once, first. |
| `gridScratchLen(grid, top)` | grid, top degree | the work length for the grid |
| `spinScratchLen(top)` | top degree | the work length for spin fields |
| `vectorWorkLen(top, nSide)` | top degree, HEALPix side | the work length of the vector functions |
| `decoupleWorkLen(n)` | bin count | the work length of `decouple` |
| `apodisedCapWorkLen(top)` | top degree | the work length of `apodisedCapSpectrum` |
| `gaussLegendreRings(count)` | ring count | `{ cosines, weights }` |
| `legendreColumn(m, cosine, count)` | order, cosine, length | normalised Legendre values for degrees `m` on |
| `legendreValue(m, degree, x)` | order, degree, cosine | one normalised Legendre value |
| `ringWeights(grid)` | grid | `{ cosines, weights }` |
| `coefficientIndex(top, l, m)` | top degree, degree, order | index of the coefficient |
| `synthesisAt(coefficients, top, longitude, cosine)` | coefficients, radians, cosine | one map value |
| `synthesis(coefficients, top, grid, options?)` | coefficients, grid | the map; with `stdDev`, `{ map, uncertainty }` |
| `analysis(map, grid, top, options?)` | map, grid | coefficients; with `stdDev`, `{ coefficients, variance }` |
| `wignerD(l, beta)` | degree, radians | the rotation matrix of degree `l` |
| `rotate(coefficients, top, alpha, beta, gamma, options?)` | coefficients, Euler angles in radians | rotated coefficients; with `stdDev`, `{ coefficients, uncertainty }` |
| `powerSpectrum(coefficients, top, options?)` | coefficients | power for each degree; with `stdDev`, `{ power, uncertainty, noiseBias }` |
| `spinColumn(spin, m, theta, count)` | spin, order, colatitude in radians, length | spin harmonic values |
| `spinValue(spin, m, degree, theta)` | spin, order, degree, colatitude | one spin harmonic value |
| `equalAreaRings(nSide)` | the side count | the ring cosines of the equal area grid |
| `equalAreaPixels(nSide)` | the side count | the pixel count |
| `spinCoefficientIndex(top, l, m)` | top degree, degree, order | index of a spin coefficient |
| `spinSynthesis(spin, coefficients, top, nSide, options?)` | spin, coefficients | the map; with `stdDev`, `{ map, variance }` |
| `spinAnalysis(spin, map, nSide, top, options?)` | spin, map | coefficients; with `stdDev`, `{ coefficients, variance }` |
| `spinAnalysisRefined(spin, map, nSide, top, iterations)` | as above, plus the iteration count | refined coefficients |
| `polar(value, variance)` | a complex value and its 3 variance numbers | `{ amplitude, amplitudeStdDev, phase, phaseStdDev }`; phase in radians |
| `gradientField(coefficients, top, radius, nSide)` | scalar coefficients, sphere radius | `{ north, east }` for each pixel |
| `vectorSynthesis(gradient, curl, top, radius, nSide)` | two coefficient arrays, sphere radius | `{ north, east }` for each pixel |
| `vectorAnalysis(north, east, nSide, top, radius, iterations)` | wind field, sphere radius | `{ gradient, curl }` coefficients |
| `divergence(north, east, nSide, top, radius, iterations)` | wind field, sphere radius | coefficients of the divergence |
| `verticalCurl(north, east, nSide, top, radius, iterations)` | wind field, sphere radius | coefficients of the vertical curl |
| `laplacian(coefficients, top, radius, options?)` | coefficients, sphere radius | new coefficients; with `stdDev`, `{ coefficients, uncertainty }` |
| `inverseLaplacian(coefficients, top, radius, options?)` | coefficients, sphere radius | new coefficients (degree 0 is zero); with `stdDev`, `{ coefficients, uncertainty }` |
| `gaussianSmooth(coefficients, top, radius, sigma, options?)` | coefficients, radius, width | new coefficients; with `stdDev`, `{ coefficients, uncertainty }` |
| `wigner3j(j1, j2, j3, m1, m2, m3)` | three degrees, three orders | one 3j symbol |
| `wigner3jRange(j1, j2, m1, m2)` | two degrees, two orders | `{ first, count }` of the allowed `j3` |
| `wigner3jAll(j1, j2, m1, m2)` | two degrees, two orders | `{ first, values }` for all allowed `j3` |
| `clebschGordan(j1, m1, j2, m2, j, m)` | three degrees, three orders | one coefficient |
| `gaunt(l1, l2, l3, m1, m2, m3)` | three degrees, three orders | one coefficient |
| `maskCoupling(w, top)` | mask power spectrum | coupling matrix, `(top + 1)^2` numbers, row first |
| `binMatrix(m, top, edges)` | coupling matrix, bin edges | binned matrix, one row and column for each bin |
| `binSpectrum(c, edges)` | spectrum, bin edges | the mean of each bin |
| `decouple(k, n, c, options?)` | binned matrix, bin count, spectrum | decoupled spectrum; with `stdDev`, `{ spectrum, uncertainty }` |
| `apodisedCap(theta, radius, width)` | angle, cap radius, edge width in radians | the mask value, 0 to 1 |
| `apodisedCapSpectrum(radius, width, top)` | cap radius, edge width in radians | power for each degree 0 to `top` |
| `memoryBytes()` | none | the bytes that the module holds |

The full rules of each function are on the [functions page](../../docs/pages/functions.md).

## Functions this page does not offer

Each function of the C header is in this package. The work-size functions `vector_work_len`, `decouple_work_len` and `apodised_cap_work_len` are not: the package finds the work size inside each call. A form with `_u` in C is the option `stdDev` of the plain function.

For example, `gaunt(0, 0, 0, 0, 0, 0)` gives `0.28209479177387814`, `wigner3j(1, 1, 0, 0, 0, 0)` gives `-0.5773502691896258`, `wigner3jRange(1, 1, 0, 0)` gives `{ first: 0, count: 3 }` and `binSpectrum([1, 2, 3, 4], [0, 2, 4])` gives `[1.5, 3.5]`. A wrong input throws `ShtError` with the name of the argument, for example `wigner3j(1, 1, 1, 2, 0, 0)` names `m1`.

## Release notes

- Unreleased: add the vector, Wigner 3j, Clebsch-Gordan, Gaunt and masked-sky spectrum functions.
- 0.1.0: first JavaScript package. It covers every function of the wasm module.

More: [ricemath-sht on GitHub](https://github.com/ricemath/ricemath-sht/tree/main/wasm/js) .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
