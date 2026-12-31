# Recover coefficients

Use `analysis` to find the wave patterns in a measured real map.
Give samples on a complete ring grid.
The example finds the degree-zero coefficient of a constant temperature map.

## Rust example

Map samples and coefficients use kelvin (K).

```rust
use ricemath_sht::{Complex, Grid, Rings, analysis};
fn main() -> Result<(), ricemath_sht::Error> {
    let grid = Grid { rings: Rings::GaussLegendre(1), longitudes: 1 };
    let map = [1.0_f64];
    let mut a = [Complex::new(0.0_f64, 0.0)];
    let mut scratch = vec![0.0; grid.scratch_len(0)?];
    analysis(&map, grid, 0, &mut a, &mut scratch)?;
    println!("a00: {:.6} K", a[0].re);
    Ok(())
}
```

## Python example

```python
from pyrmathsht import Grid, analysis
coefficients = analysis([1.0], Grid("gauss_legendre", 1, 1), 0)
print(f"a00: {coefficients[0].real:.6f} K")
```

Both programs print:

```text
a00: 3.544908 K
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `map` | K | Finite; rings * longitudes samples | Input or length error |
| `grid` | counts | Gauss rings >= `top+1`; longitudes >= `2*top+1`; each <= 65535 | Input error |
| `top` | degree | 0 through 16384 | Input error |
| `coefficients`, `scratch` | K; work slots | `(top+1)*(top+2)/2` coefficients; work >= `scratch_len(top)` | Length error |

## Errors and what to do

Rust returns `Error::InvalidInput`, `Error::Length` or `Error::Overflow`.
Check finite samples and grid counts. Resize buffers or rescale extreme samples.
Python allocates buffers and raises `ShtError` or `ShtOverflowError`.

## Pitfalls

Keep all rings and longitudes. This call does not accept missing pixels.
Samples run north to south, then by longitude `2*pi*j/longitudes` radians.
Equiangular grids need at least `2*(top+1)` rings.
Order-zero coefficients are real. Stored positive orders use conjugate symmetry.
The coefficient is not the mean: the example mean is 1 K.
Rust `f32` has less precision than `f64`. Python uses `f64`.
Use `analysis_u` when samples have independent measurement errors.

## Related

See [make a map](make-a-map.md), [measure power](measure-power.md)
and [uncertainty](numbers-with-an-uncertainty.md).
Rules: [transform source](../../src/transform.rs) and [grid specification](../../spec/transform_grid.yaml).
The [function list](../pages/functions.md) explains `analysis` and `coefficient_index`.
