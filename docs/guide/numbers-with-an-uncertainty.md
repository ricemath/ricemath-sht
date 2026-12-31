# Numbers with an uncertainty

Start with a plain call. It takes a map and gives coefficients. It has no uncertainty.

```rust
analysis(&map, grid, 0, &mut a, &mut scratch)?;
```

## Without uncertainty nothing changes

The plain functions (`analysis`, `synthesis`, `rotate`, `power_spectrum`) are the same as before. Their values do not change when you add an uncertainty. The uncertain call gives the same value, bit for bit, and adds a variance beside it.

## Which form this library has

This library has the array form: you give an array of standard deviations (`std_dev`) beside the data. The array has one entry for all samples, or one entry for each sample. The uncertain functions end in `_u`: `synthesis_u`, `analysis_u`, `rotate_u` and `power_spectrum_u`. `polar` turns a complex value and its variance into an amplitude and a phase with uncertainties.

Use it when your input values come from a measurement with a known error.

`std_dev` is the standard deviation of one input value, in the unit of that value. It says how far a measured value can be from the true value. A `std_dev` of 0 means the number is exact. The errors of different samples are independent.

## One example from daily work

You measure a temperature on a small grid of 2 rings with 4 points each. Each value has an error of 0.1. You want the mean level. The coefficient of degree 0 is the mean times the square root of 4 pi, about 3.5449.

The example is `examples/guide_uncertainty.rs`. The gate runs it and compares its output with these lines.

```text
plain: 35.4491
with uncertainty: 35.4491 +- 0.1253
exact: 35.4491 +- 0.0000
```

The value is the same on all three lines. Only the uncertainty changes. With `std_dev` 0 the result is exact and its uncertainty is 0.

In Rust:

```rust
analysis_u(&map, &[0.1], grid, 0, &mut a, &mut v, &mut scratch)?;
```

In Python the same call is `analysis(map, grid, 0, std_dev=0.1)`. It gives the coefficients and their variances. The Python page `python/README.md` has the details. The gate does not run this Python line.

Other language folders have an uncertain call too. See their README.md files.

## Warnings and results that are not available

A bad input gives an error, not a number. A `std_dev` that is negative, not finite or of the wrong length gives `Error::InvalidInput` or a length error. The outputs stay unchanged. `polar` gives an error when the value is zero within its uncertainty, because the phase has no meaning there.

## Inputs that depend on each other

The functions assume that the errors of different samples are independent. For one complex coefficient, the real and the imaginary part can depend on each other. This is the covariance in `ComplexVariance`. The library gives it. It does not take a covariance between input samples.

## The method is first order

The linear transforms (`synthesis_u`, `analysis_u`, `rotate_u`) give exact variances. `power_spectrum_u` and `polar` use first derivatives: the result is good when the uncertainty is small against the value. The method of each function is in `docs/methods/`.

## What is exact and what is measured

Exact: the grid, the degree, the angles and the ring weights. They have no uncertainty. Measured: the map values and the coefficients that you give to `synthesis_u`. Only these have a `std_dev`.
