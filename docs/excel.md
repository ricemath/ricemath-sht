# SHT Excel add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

Office.js custom functions for the `ricemath-sht` library.
The functions run in the Excel formula engine of a worksheet through a WebAssembly module.

## Status

Nothing is published. There is no AppSource entry and no npm package.
The XLL add-in (`excel-xll/`) follows as a separate chain.

## Functions

All functions have the namespace `SHT`. Type them in a cell as `=SHT.<ID>(...)`.
The functions use double precision only. A function that gives a list returns a range that spills.
The Rust function is the function of the library that the add-in calls through the wasm wrapper.

| Excel name | Arguments, with units and ranges | Rust function |
| --- | --- | --- |
| `SHT.LEGENDRE_COLUMN` | `m`: Order, a whole number from 0 to 16384; `cosine`: Cosine of the colatitude, a number from -1 to 1; `count`: Number of degrees, a whole number from 1 to 16385 - m | `legendre_column` |
| `SHT.LEGENDRE_VALUE` | `m`: Order, a whole number from 0 to 16384; `degree`: Degree, a whole number from m to 16384; `x`: Cosine of the colatitude, a number from -1 to 1 | `legendre_value` |
| `SHT.GAUSS_LEGENDRE_RINGS` | `count`: Number of rings, a whole number from 1 to 65535 | `gauss_legendre_rings` |
| `SHT.POLAR` | `value`: Range of the real and imaginary parts, in the unit of the value; `variance`: Range of the variance of re, variance of im and covariance, in unit squared | `polar` |
| `SHT.WIGNER_D` | `l`: Degree, a whole number from 0 to 16384; `beta`: Rotation angle, a number in radian | `wigner_d` |
| `SHT.ROTATE` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384; `alpha`: First angle, a number in radian; `beta`: Second angle, a number in radian; `gamma`: Third angle, a number in radian | `rotate` |
| `SHT.ROTATE_U` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384; `alpha`: First angle, a number in radian; `beta`: Second angle, a number in radian; `gamma`: Third angle, a number in radian | `rotate_u` |
| `SHT.POWER_SPECTRUM` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384 | `power_spectrum` |
| `SHT.POWER_SPECTRUM_U` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384 | `power_spectrum_u` |
| `SHT.SPIN_COLUMN` | `spin`: Spin weight, a whole number from -16384 to 16384; `m`: Order, a whole number from -16384 to 16384; `theta`: Colatitude, a number from 0 to pi in radian; `count`: Number of degrees, a whole number from 1 to 16385 | `spin_column` |
| `SHT.SPIN_VALUE` | `spin`: Spin weight, a whole number from -16384 to 16384; `m`: Order, a whole number from -16384 to 16384; `degree`: Degree, a whole number from 0 to 16384; `theta`: Colatitude, a number from 0 to pi in radian | `spin_value` |
| `SHT.EQUAL_AREA_RINGS` | `n_side`: Pixels on a side, a whole number from 1 to 8192 | `equal_area_rings` |
| `SHT.SPIN_SCRATCH_LEN` | `top`: Highest degree, a whole number from 0 to 16384 | `spin_scratch_len` |
| `SHT.EQUAL_AREA_PIXELS` | `n_side`: Pixels on a side, a whole number from 1 to 8192 | `equal_area_pixels` |
| `SHT.SPIN_COEFFICIENT_INDEX` | `top`: Highest degree, a whole number from 0 to 16384; `l`: Degree, a whole number from 0 to top; `m`: Order, a whole number from -l to l | `spin_coefficient_index` |
| `SHT.SPIN_SYNTHESIS` | `spin`: Spin weight, a whole number from -16384 to 16384; `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384; `n_side`: Pixels on a side, a whole number from 1 to 8192 | `spin_synthesis` |
| `SHT.SPIN_SYNTHESIS_U` | `spin`: Spin weight, a whole number from -16384 to 16384; `coefficients`: Range of re and im columns, row by row, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384; `n_side`: Pixels on a side, a whole number from 1 to 8192 | `spin_synthesis_u` |
| `SHT.SPIN_ANALYSIS` | `spin`: Spin weight, a whole number from -16384 to 16384; `map`: Range of re and im columns, row by row, in the unit of the field; `n_side`: Pixels on a side, a whole number from 1 to 8192; `top`: Highest degree, a whole number from 0 to 16384 | `spin_analysis` |
| `SHT.SPIN_ANALYSIS_U` | `spin`: Spin weight, a whole number from -16384 to 16384; `map`: Range of re and im columns, row by row, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `n_side`: Pixels on a side, a whole number from 1 to 8192; `top`: Highest degree, a whole number from 0 to 16384 | `spin_analysis_u` |
| `SHT.SPIN_ANALYSIS_REFINED` | `spin`: Spin weight, a whole number from -16384 to 16384; `map`: Range of re and im columns, row by row, in the unit of the field; `n_side`: Pixels on a side, a whole number from 1 to 8192; `top`: Highest degree, a whole number from 0 to 16384; `iterations`: Number of iterations, a whole number from 0 to 1000 | `spin_analysis_refined` |
| `SHT.RING_WEIGHTS` | `rings`: Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy; `count`: Number of rings, a whole number from 1 to 65535 | `ring_weights` |
| `SHT.COEFFICIENT_INDEX` | `top`: Highest degree, a whole number from 0 to 16384; `l`: Degree, a whole number from 0 to top; `m`: Order, a whole number from 0 to l | `coefficient_index` |
| `SHT.SYNTHESIS_AT` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384; `longitude`: Longitude, a number in radian; `cosine`: Cosine of the colatitude, a number from -1 to 1 | `synthesis_at` |
| `SHT.SYNTHESIS` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384; `rings`: Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy; `count`: Number of rings, a whole number from 1 to 65535; `longitudes`: Samples on each ring, a whole number from 1 to 65535 | `synthesis` |
| `SHT.SYNTHESIS_U` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `top`: Highest degree, a whole number from 0 to 16384; `rings`: Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy; `count`: Number of rings, a whole number from 1 to 65535; `longitudes`: Samples on each ring, a whole number from 1 to 65535 | `synthesis_u` |
| `SHT.ANALYSIS` | `map`: Column of the map, ring by ring, in the unit of the field; `rings`: Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy; `count`: Number of rings, a whole number from 1 to 65535; `longitudes`: Samples on each ring, a whole number from 1 to 65535; `top`: Highest degree, a whole number from 0 to 16384 | `analysis` |
| `SHT.ANALYSIS_U` | `map`: Column of the map, ring by ring, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `rings`: Ring kind: 0 gauss-legendre, 1 clenshaw-curtis, 2 fejer, 3 driscoll-healy; `count`: Number of rings, a whole number from 1 to 65535; `longitudes`: Samples on each ring, a whole number from 1 to 65535; `top`: Highest degree, a whole number from 0 to 16384 | `analysis_u` |
| `SHT.GRADIENT_FIELD` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length; `n_side`: Grid size, a whole number from 1 to 4096 | `gradient_field` |
| `SHT.VECTOR_SYNTHESIS` | `gradient`: Range of re and im columns, row by row, in the unit of the field; `curl`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length; `n_side`: Grid size, a whole number from 1 to 4096 | `vector_synthesis` |
| `SHT.VECTOR_ANALYSIS` | `north`: Column of the north component, pixel by pixel from the north pole, in the unit of the wind; `east`: Column of the east component, pixel by pixel from the north pole, in the unit of the wind; `n_side`: Grid size, a whole number from 1 to 4096; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length; `iterations`: Number of refinement steps, a whole number from 0 to 100 | `vector_analysis` |
| `SHT.DIVERGENCE` | `north`: Column of the north component, pixel by pixel from the north pole, in the unit of the wind; `east`: Column of the east component, pixel by pixel from the north pole, in the unit of the wind; `n_side`: Grid size, a whole number from 1 to 4096; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length; `iterations`: Number of refinement steps, a whole number from 0 to 100 | `divergence` |
| `SHT.VERTICAL_CURL` | `north`: Column of the north component, pixel by pixel from the north pole, in the unit of the wind; `east`: Column of the east component, pixel by pixel from the north pole, in the unit of the wind; `n_side`: Grid size, a whole number from 1 to 4096; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length; `iterations`: Number of refinement steps, a whole number from 0 to 100 | `vertical_curl` |
| `SHT.LAPLACIAN` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length | `laplacian` |
| `SHT.LAPLACIAN_U` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length | `laplacian_u` |
| `SHT.INVERSE_LAPLACIAN` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length | `inverse_laplacian` |
| `SHT.INVERSE_LAPLACIAN_U` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length | `inverse_laplacian_u` |
| `SHT.GAUSSIAN_SMOOTH` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length; `sigma`: Width of the Gaussian, a number above 0, in the unit of length | `gaussian_smooth` |
| `SHT.GAUSSIAN_SMOOTH_U` | `coefficients`: Range of re and im columns, row by row, in the unit of the field; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field; `top`: Highest degree, a whole number from 0 to 1023; `radius`: Radius of the sphere, a number above 0, in the unit of length; `sigma`: Width of the Gaussian, a number above 0, in the unit of length | `gaussian_smooth_u` |
| `SHT.WIGNER_3J` | `j1`: First angular momentum, a whole number from 0; `j2`: Second angular momentum, a whole number from 0; `j3`: Third angular momentum, a whole number from 0; `m1`: First order, a whole number; `m2`: Second order, a whole number; `m3`: Third order, a whole number | `wigner_3j` |
| `SHT.WIGNER_3J_RANGE` | `j1`: First angular momentum, a whole number from 0; `j2`: Second angular momentum, a whole number from 0; `m1`: First order, a whole number; `m2`: Second order, a whole number | `wigner_3j_range` |
| `SHT.WIGNER_3J_ALL` | `j1`: First angular momentum, a whole number from 0; `j2`: Second angular momentum, a whole number from 0; `m1`: First order, a whole number; `m2`: Second order, a whole number | `wigner_3j_all` |
| `SHT.CLEBSCH_GORDAN` | `j1`: First angular momentum, a whole number from 0; `m1`: First order, a whole number; `j2`: Second angular momentum, a whole number from 0; `m2`: Second order, a whole number; `j`: Total angular momentum, a whole number from 0; `m`: Order, a whole number | `clebsch_gordan` |
| `SHT.GAUNT` | `l1`: First degree, a whole number from 0; `l2`: Second degree, a whole number from 0; `l3`: Third degree, a whole number from 0; `m1`: First order, a whole number; `m2`: Second order, a whole number; `m3`: Third order, a whole number | `gaunt` |
| `SHT.MASK_COUPLING` | `w`: Column of the power spectrum of the mask, degrees from 0, not negative; `top`: Highest degree, a whole number from 0 to 1023 | `mask_coupling` |
| `SHT.BIN_MATRIX` | `bin_m`: Range of the coupling matrix, top + 1 rows and columns, unitless; `top`: Highest degree, a whole number from 0 to 1023; `edges`: Column of bin edges, whole numbers that rise, from 0 | `bin_matrix` |
| `SHT.BIN_SPECTRUM` | `c`: Column of the spectrum, one value for each degree or bin; `edges`: Column of bin edges, whole numbers that rise, from 0 | `bin_spectrum` |
| `SHT.DECOUPLE` | `k`: Range of the binned coupling matrix, n rows and n columns; `n`: Number of bins, a whole number from 1; `c`: Column of the spectrum, one value for each degree or bin | `decouple` |
| `SHT.DECOUPLE_U` | `k`: Range of the binned coupling matrix, n rows and n columns; `n`: Number of bins, a whole number from 1; `c`: Column of the spectrum, one value for each degree or bin; `std_dev`: One standard uncertainty, or one for each value, in the unit of the field | `decouple_u` |
| `SHT.APODISED_CAP` | `theta`: Angle from the cap centre, a number from 0 to pi, in radian; `radius`: Radius of the cap, a number from 0 to pi, in radian; `width`: Width of the apodised edge, a number from 0, in radian | `apodised_cap` |
| `SHT.APODISED_CAP_SPECTRUM` | `radius`: Radius of the cap, a number from 0 to pi, in radian; `width`: Width of the apodised edge, a number from 0, in radian; `top`: Highest degree, a whole number from 0 to 2046 | `apodised_cap_spectrum` |

## Functions this page does not offer

The vector harmonics, gradient, Laplacian, Wigner 3j, Clebsch-Gordan, Gaunt and masked-sky spectrum functions are not in the add-in. The add-in calls the WebAssembly module, which calls the C library, and the C library has no export for them yet.

## Errors

A bad argument gives an Excel error. The hover text of the cell shows the message.
The message has the form `<argument>: <reason>`.

| Library error kind | Excel error |
| --- | --- |
| `invalid`, `null` | `#NUM!` |
| `length`, `overflow`, `internal` | `#VALUE!` |

Other exceptions are not changed. They show the failure of the add-in itself.

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the wasm module and starts it.
- The page then connects each function to its `@customfunction` name.
- `excel/generated/functions.json` is made from the JSDoc of `excel/src/functions.ts`. Do not edit it by hand.
- The calculation is done in Rust. The TypeScript code only changes the shape of the data.

## Build and sideload

These are owner steps. The gate does not run them.
The URLs in the manifest are placeholders.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, choose Insert > Add-ins > Upload My Add-in, and choose `excel/manifest.xml`.
4. The online `office-addin-manifest validate` is a check for the owner.

## Lint and tests

The gate runs these Excel steps: the check of `functions.json`, `tsc --strict`, `eslint` with `typescript-eslint`, `prettier --check`, the manifest check, the Node tests over the wasm module, and the add-in build.
Install the host tools with:

```text
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Write a lint exception only in this form:

```text
// eslint-disable-next-line <rule> -- <reason>
```

## Example

The example loads the wasm module from its first argument.
Run it with `node --experimental-strip-types excel/examples/example.ts <wasm file>`.
It prints each formula with its value (12 significant digits) or its error.
The test `excel/tests/docs.test.ts` keeps this output equal to the real output.

<!-- expected output of excel/examples/example.ts -->
```text
=SHT.LEGENDRE_VALUE(2, 3, 0.5)              0.383244553662
=SHT.GAUSS_LEGENDRE_RINGS(2)                0.57735026919 1 -0.57735026919 1
=SHT.EQUAL_AREA_PIXELS(4)                   192
=SHT.COEFFICIENT_INDEX(4, 2, 1)             6
=SHT.POLAR(A1:B1, C1:C3)                    5 0.1 0.927295218002 0.02
=SHT.LEGENDRE_VALUE(3, 2, 0.5)              #NUM! degree: must not be below m
=SHT.POLAR(A1:C1, C1:C3)                    #VALUE! value: must have 2 numbers
```

The source:

```ts
import { readFileSync } from "node:fs";
import * as wasm from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import {
  coefficientIndex,
  equalAreaPixels,
  gaussLegendreRings,
  legendreValue,
  polar,
} from "../src/functions.ts";

const path = process.argv[2];
if (path === undefined || path === "") {
  throw new Error("usage: example.ts <path of the wasm module>");
}
wasm.initSync(readFileSync(path));
setEngine({ f64: wasm });

/** Twelve significant digits, as an Excel cell shows them. */
function show(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}

/** One line of the table: the formula and its first value or its error. */
function line(formula: string, run: () => (number | string)[][]): string {
  try {
    const cells = run().flat().map(show).join(" ");
    return `${formula.padEnd(44)}${cells}`;
  } catch (error: unknown) {
    const text = error instanceof Error ? error.message : String(error);
    return `${formula.padEnd(44)}${text}`;
  }
}

const rows = [
  line("=SHT.LEGENDRE_VALUE(2, 3, 0.5)", () => [[legendreValue(2, 3, 0.5)]]),
  line("=SHT.GAUSS_LEGENDRE_RINGS(2)", () => gaussLegendreRings(2)),
  line("=SHT.EQUAL_AREA_PIXELS(4)", () => [[equalAreaPixels(4)]]),
  line("=SHT.COEFFICIENT_INDEX(4, 2, 1)", () => [[coefficientIndex(4, 2, 1)]]),
  line("=SHT.POLAR(A1:B1, C1:C3)", () => polar([[3, 4]], [[0.01], [0.01], [0]])),
  line("=SHT.LEGENDRE_VALUE(3, 2, 0.5)", () => [[legendreValue(3, 2, 0.5)]]),
  line("=SHT.POLAR(A1:C1, C1:C3)", () => polar([[3, 4, 5]], [[0.01], [0.01], [0]])),
];
console.log(rows.join("\n"));
```

## Release notes

No release is published yet. The list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sht/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
