# ricemath-sht

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

## Examples from daily work

Each example is a program in the folder `examples/`. The gate runs each program and compares its output with the block below. Run one yourself with `cargo run --offline --example NAME`.

### Mean temperature of the Earth

Three rings of stations give the mean temperature in kelvin: 250 K in the north, 300 K near the equator and 280 K in the south. The weights of a Gauss-Legendre grid add up to 2. The sum of weight times temperature, divided by 2, is the mean over the sphere. Program: `examples/daily_mean_temperature.rs`.

<!-- example: daily_mean_temperature -->
```text
mean temperature = 280.556 K
```

### Strength of a gravity map at each size of pattern

A map of the gravity anomaly has two non-zero coefficients, in mGal: degree 1 order 0 is 3, and degree 2 order 1 is 1 + 2i. `power_spectrum` gives the mean squared coefficient of each degree. Degree 1 gives 3 squared over 3 = 3. Degree 2 gives 2 times (1 + 4) over 5 = 2. Program: `examples/daily_power_curve.rs`.

<!-- example: daily_power_curve -->
```text
degree 0: power = 0.0000 mGal^2
degree 1: power = 3.0000 mGal^2
degree 2: power = 2.0000 mGal^2
```

### Area of one pixel of an equal-area map

An equal-area map with `n_side` 8 has 768 pixels. The Earth has a radius of 6371 km, so its area is 4 pi r^2. Each pixel has the same area: the whole area divided by 768. Program: `examples/daily_pixel_area.rs`.

<!-- example: daily_pixel_area -->
```text
pixels = 768
area of one pixel = 664146.4 km^2
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
