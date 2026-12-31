# Choose a ring grid

Use `gauss_legendre_rings` to get ring positions and integration weights.
The positions are cosines of colatitude, from north to south.
Use `ring_weights` when you need another ring family.

## Rust example

This grid has two rings. Positions and weights have no unit.

```rust
use ricemath_sht::gauss_legendre_rings;
fn main() -> Result<(), ricemath_sht::Error> {
    let (mut z, mut w) = ([0.0_f64; 2], [0.0_f64; 2]);
    gauss_legendre_rings(&mut z, &mut w)?;
    println!("north cosine: {:.6}; weight: {:.6}", z[0], w[0]);
    Ok(())
}
```

## Python example

```python
from pyrmathsht import gauss_legendre_rings
z, w = gauss_legendre_rings(2)
print(f"north cosine: {z[0]:.6f}; weight: {w[0]:.6f}")
```

Both programs print:

```text
north cosine: 0.577350; weight: 1.000000
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `cosines`, `weights` | none | Equal lengths, 1 through 65535 | `Error::Length` |
| Python `count` | rings | 1 through 65535 | `ShtError` |

Rust takes the count from the buffers. Python allocates both buffers.

## Errors and what to do

Match the buffer lengths. Use a supported positive count.
Python raises `ShtError`; an integer that cannot fit raises `ShtOverflowError`.

## Pitfalls

A cosine is not an angle. Use its arccosine to get colatitude in radians.
Gauss-Legendre rings do not include the poles. One ring is the equator.
Weights sum to 2. They integrate over cosine, not over longitude.
Rust accepts `f32`; its outputs have less precision. Python uses `f64`.
A transform needs at least `top+1` Gauss-Legendre rings.
Other ring families need at least `2*(top+1)` rings.
Every transform needs at least `2*top+1` longitudes.

## Related

See [make a map](make-a-map.md) and the [guide index](index.md).
The [function list](../pages/functions.md) explains `ring_weights`.
Limits and rules: [quadrature source](../../src/quadrature.rs),
[grid source](../../src/transform.rs) and [specification](../../spec/quadrature.yaml).
