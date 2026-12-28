# ricemath-sht for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sht/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sht/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sht/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sht/blob/main/vb/README.md)

This package calls the ricemath-sht C library from PHP 8.2 or later.
It turns a map on a sphere into coefficients, and it turns coefficients back into a map.
It rotates coefficients, gives the power at each degree, and carries a standard deviation through each uncertain call.
The namespace is `RiceMath\Sht`.
The code uses the FFI extension. It has no other package.

## Install

Copy the `php/` folder into your project.
Build the C library from this repository:

```sh
cargo build --release --offline --locked -p ricemath-sht-capi
```

Use a Composer path repository. Point it at the copied `php/` folder.
The package name in that folder is `ricemath/sht`.
Add the path repository and the package name in your `composer.json`.
Do not run a `composer require ricemath/` command.

```json
{
    "repositories": [
        {"type": "path", "url": "php"}
    ],
    "require": {
        "ricemath/sht": "@dev"
    }
}
```

Set `RICEMATH_SHT_LIB` to the built library file, or copy that file into `php/lib/`.
The loader tries three places, in this order:

1. The file named by `RICEMATH_SHT_LIB`.
2. `libricemath_sht_capi.so`, `libricemath_sht_capi.dylib` or `ricemath_sht_capi.dll` in `php/lib/`.
3. The same file names on the system search path.

When none of them loads, the error names each path that was tried.

## FFI on a command and on a web server

The calls need the FFI extension.
On a command, run PHP with `ffi.enable=1`.
A web server does not enable FFI for a request.
Keep `ffi.enable=preload`.
Put a preload script in `opcache.preload`.
That script loads this package with `RiceMath\Sht\Library::ffi()` while the server starts.
A request then uses the preloaded library.
Do not set `ffi.enable=true` for a public web server.

## Example

```php
<?php
declare(strict_types=1);
error_reporting(E_ALL);
$here = __DIR__;
$autoload = '';
for ($i = 0; $i < 8; $i++) {
    if (is_file($here . '/php/src/autoload.php')) {
        $autoload = $here . '/php/src/autoload.php';
        break;
    }
    if (is_file($here . '/src/autoload.php')) {
        $autoload = $here . '/src/autoload.php';
        break;
    }
    $parent = dirname($here);
    if ($parent === $here) {
        break;
    }
    $here = $parent;
}
if ($autoload === '') {
    fwrite(STDERR, "Cannot find php/src/autoload.php\n");
    exit(1);
}
require $autoload;
use RiceMath\Sht\Sht;
echo 'index=' . Sht::coefficientIndex(2, 2, 1) . "\n";
$power = Sht::powerSpectrum([1.0625, 0.0], 0);
echo 'power=' . $power[0] . "\n";
```

Output:

```text
index=4
power=1.12890625
```

## Errors

A rejected input throws `ShtException`.
`kind` is an `ErrorKind`: `Invalid`, `Length`, `Overflow`, `NullBuffer` or `Internal`.
`argument` is the name from the C library.
`reason` is the text from the C library.
The process continues after the error.

```php
<?php
declare(strict_types=1);
use RiceMath\Sht\Grid;
use RiceMath\Sht\Sht;
use RiceMath\Sht\ShtException;
try {
    Sht::synthesis([0.0, 0.0], 1, new Grid(0, 2, 5));
} catch (ShtException $error) {
    echo $error->kind->name . ' ' . $error->argument . ' ' . $error->reason . "\n";
}
```

Output:

```text
Length coefficients wrong buffer length
```

## A result with a standard deviation

`Sht::polar` turns a complex value and its variance into an amplitude and a phase.
Each of those has a standard deviation.
Read `amplitude` with `amplitudeStdDev`, and read `phase` with `phaseStdDev`.
The standard deviation of the amplitude uses the unit of the value.
The standard deviation of the phase is in radians.
When the value is zero within its standard deviation, the phase has no meaning and the call fails.

```php
<?php
declare(strict_types=1);
use RiceMath\Sht\Sht;
$polar = Sht::polar(3.0, 4.0, [0.01, 0.01, 0.0]);
echo $polar->amplitude . "\n";
echo $polar->amplitudeStdDev . "\n";
```

Output:

```text
5
0.1
```

## Functions

`Native` has one static method for each C function.
Pass an array.
A number field is a key.
An input buffer is a list of numbers. Complex values are real, then imaginary.
An output buffer is the number of elements.
A grid is `kind`, `count` and `longitudes`.
The method returns the output lists.
`Sht` wraps the calls in the example.
The float form and the uncertain form share the line of the function.
A bulk call and a batch call each have a line.

<!-- functions:begin -->
| Function | What it does | Inputs | Result |
| --- | --- | --- | --- |
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
