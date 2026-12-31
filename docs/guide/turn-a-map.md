# Turn a map

Use `rotate` to turn a whole map by changing its coefficients.
Then use `synthesis` to see the map in its new orientation.
The example turns a degree-one pattern around the polar axis.

## Rust example

Coefficients use kelvin (K). Angles use radians.

```rust
use ricemath_sht::{Complex, rotate};
fn main() -> Result<(), ricemath_sht::Error> {
    let mut a = [Complex::new(0.0_f64, 0.0); 3];
    a[2] = Complex::new(1.0, 0.0); // degree 1, order 1
    rotate(&mut a, 1, core::f64::consts::FRAC_PI_2, 0.0, 0.0,
           &mut [0.0_f64; 13])?;
    println!("a11 imaginary: {:.6} K", a[2].im);
    Ok(())
}
```

## Python example

```python
from math import pi
from pyrmathsht import rotate
coefficients = rotate([0j, 0j, 1+0j], 1, pi/2, 0.0, 0.0)
print(f"a11 imaginary: {coefficients[2].imag:.6f} K")
```

Both programs print:

```text
a11 imaginary: -1.000000 K
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `coefficients` | K | Finite; `(top+1)*(top+2)/2` entries; order zero real | Input or length error |
| `top` | degree | 0 through 1024 | Input error |
| `alpha`, `beta`, `gamma` | radians | Finite | Input error |
| `scratch` | work slots | At least `(2*top+1)^2 + 2*(top+1)` | Length error |

## Errors and what to do

Rust returns `Error::InvalidInput` or `Error::Length` for invalid inputs.
Check the named input and grow the scratch buffer. Use a supported degree.
Python allocates scratch and raises `ShtError` or `ShtOverflowError`.

## Pitfalls

Rust changes coefficients in place. Python returns a new list.
The phase convention is `D_ab = exp(-i*a*alpha) d_ab(beta) exp(-i*b*gamma)`.
Do not pass degrees as angles. Order-zero imaginary parts must be zero.
`top=0` is valid: a constant map does not change under rotation.
The rotation degree limit is lower than the scalar transform limit.
Use `f64` when `f32` angle rounding is too large. Python uses `f64`.

## Related

See [recover coefficients](recover-coefficients.md), [make a map](make-a-map.md)
and [measure power](measure-power.md).
Rules: [rotation source](../../src/rotation.rs) and [specification](../../spec/rotation_rotate.yaml).
The [function list](../pages/functions.md) explains `rotate`, `rotate_u` and `wigner_d`.
