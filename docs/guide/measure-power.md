# Measure power

Use `power_spectrum` to find the mean squared coefficient at each degree.
It summarizes the strength of patterns at each angular scale.
Start with coefficients from `analysis`.

## Rust example

A degree-zero temperature coefficient of 2 K has power 4 K squared.

```rust
use ricemath_sht::{Complex, power_spectrum};
fn main() -> Result<(), ricemath_sht::Error> {
    let a = [Complex::new(2.0_f64, 0.0)];
    let mut power = [0.0_f64];
    power_spectrum(&a, 0, &mut power)?;
    println!("C0: {:.6} K^2", power[0]);
    Ok(())
}
```

## Python example

```python
from pyrmathsht import power_spectrum
power = power_spectrum([2+0j], 0)
print(f"C0: {power[0]:.6f} K^2")
```

Both programs print:

```text
C0: 4.000000 K^2
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `coefficients` | K | Finite; `(top+1)*(top+2)/2` items; order zero real | Input or length error |
| `top` | degree | 0 through 16384 | Input error |
| `out` | K squared | Exactly `top+1` entries | Length error |

## Errors and what to do

Rust returns `Error::InvalidInput`, `Error::Length` or `Error::Overflow`.
Check the named input and output length. Rescale values if power overflows `f32`.
Python allocates the output and raises `ShtError` or `ShtOverflowError`.
Very large finite inputs can produce infinite power; check output finiteness.

## Pitfalls

Order zero must have no imaginary part. Do not supply negative orders.
Positive orders count twice in the sum. Divide by `2*l+1` for degree `l`.
This is `C_l`, not a sum over degrees. Its unit is the squared input unit.
`top=0` is valid. A rotation leaves the power unchanged.
Rust `f32` has less precision and range than `f64`. Python uses `f64`.
`power_spectrum_u` adds uncertainty and noise bias, not cosmic variance.

## Related

See [recover coefficients](recover-coefficients.md), [turn a map](turn-a-map.md)
and [uncertainty](numbers-with-an-uncertainty.md).
Rules: [power source](../../src/rotation.rs) and [specification](../../spec/rotation_power_spectrum.yaml).
The [function list](../pages/functions.md) explains `power_spectrum` and `power_spectrum_u`.
