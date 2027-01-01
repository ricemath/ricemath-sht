# Exact numbers in Rust

An exact number contains no measurement. Examples are integers, fractions of
integers, values defined by a standard, and mathematical constants. Round an
exact value to the float type once.

The rules are:

a. Write a fraction as two integers and one division in the float type.
Use `1.0 / 3.0`, never `0.3333333333333333`.

b. Combine exact factors before rounding. The product `(2/3) * (9/4)` is the
single fraction `3/2`.

c. Use the fewest roundings. For `1/q`, divide by the integer: `x / 3.0`.
For other factors, multiply by one constant.

d. Use products or `powi` for an integer exponent. Use `sqrt` for `1/2` and
`cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one constant.

e. Get mathematical constants from `core::f64::consts` or `core::f32::consts`.
Otherwise, use one constant with 17 significant digits. State its exact formula
in a comment. For a value defined by a standard, keep all its digits.

f. Write a power of ten as `1eN`, where `N` is zero or positive.
For a negative power, divide: `x / 1e7`.

g. A measured, fitted, or chosen value is not exact. Write it as its source
prints it. Add a `cited` mark with the citation used in its documentation.

## Gate check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory tests.
Run `python3 -I tools/check_exact_numbers.py` to check the scope.
The gate runs both commands, in that order.

The checker reads the paths in `tools/exact_scope.txt`. A missing file is an
error. It reads code before the first line `#[cfg(test)]`. It skips comments,
including nested block comments, strings, raw strings, and character literals.
Lifetimes remain code. Integers, base-prefixed integers, tuple indices, ranges,
and integer method calls are not decimal literals.

The checker accepts a decimal token if its exact decimal value is an integer
or a fraction whose reduced denominator is a power of two. It does not convert
the token to a float. For example, `0.125` passes and `0.1` fails without a mark.
This check detects decimal spelling. Code review must also check the arithmetic
rules above and the meaning of each mark.

Marks start at the start of a `//` comment, after optional spaces:

- `// cited: <source>` permits values on that line under rule g.
- `// cited-begin: <source>` and `// cited-end` enclose values under rule g.
- `// exact-ok: <reason>` permits only an algorithm tolerance or limit on that
  line. Do not use it for a formula value.
- `// exact-ok-begin: <reason>` and `// exact-ok-end` enclose only a table of
  constants under rule e. The reason gives the formula or generator.

Every source or reason must contain text. A missing source or reason is an
error, even on a line with no decimal. A mark within another comment's text,
such as `// note: cited: x`, does not grant an exception.

## Current scope

The scope has 12 files. It lists each tracked hand-written Rust file that the
checker accepts. Files in a `generated` folder, or with a first comment that
says a tool writes the file, stay out of scope.

These six hand-written files stay out. No value in these files was changed.
Counts refer to refused literal occurrences before any test section.

| Source file | Refused literals |
|---|---:|
| `src/legendre.rs` | 1 |
| `src/numeric_slope.rs` | 4 |
| `src/quadrature.rs` | 1 |
| `src/rotation.rs` | 3 |
| `src/spin.rs` | 1 |
| `src/wigner3j/mod.rs` | 1 |

The five exclusions named in the task still account for seven refused literals.
This checkout also has `src/number.rs`, `src/numeric_slope.rs`, and
`src/uncertain.rs`. Of these three, two pass and `src/numeric_slope.rs` fails.
There are 18 hand-written source files and four generated source files in total.
A later task can review the excluded literals. A task that adds a source file
with new functions must add its path to the scope.
