# ricemath-sht for JavaScript and TypeScript

Languages: JavaScript and TypeScript (this page), [C# and .NET](../../csharp/README.md), [Java](../../java/README.md), [Python](../../python/README.md), [C](../../docs/c-api.md).

This library does spherical harmonic transforms. It turns a map on a sphere into
coefficients and back. It also rotates coefficients, computes the power at each degree,
and carries the uncertainty of your samples through each step. It is the package
`@ricemath/sht`. It runs the Rust library as WebAssembly. It has no dependency and
works in Node.js and in a browser. It has types for TypeScript.

## Install

```text
npm install @ricemath/sht
```

To build from the repository, you need Rust with the target `wasm32-unknown-unknown`:

```text
bash wasm/build-npm.sh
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
| `memoryBytes()` | none | the bytes that the module holds |

The full rules of each function are on the [functions page](../../docs/pages/functions.md).

## Functions this page does not offer

The vector harmonics, gradient, Laplacian, Wigner 3j, Clebsch-Gordan, Gaunt and masked-sky spectrum functions are not in this package. This package calls the C library, and the C library has no export for them yet.

## Release notes

- 0.1.0: first JavaScript package. It covers every function of the wasm module.

More: [ricemath-sht on GitHub](https://github.com/ricemath/ricemath-sht/tree/main/wasm/js) .

<!-- user-page -->
