# Make a map

Use `synthesis` to turn real-map coefficients into samples on a sphere.
Use `synthesis_at` for one point.
The example makes a constant temperature map from its degree-zero coefficient.

## Rust example

Coefficients and samples use kelvin (K). The grid has one equatorial sample.

```rust
use ricemath_sht::{Complex, Grid, Rings, synthesis};
fn main() -> Result<(), ricemath_sht::Error> {
    let grid = Grid { rings: Rings::GaussLegendre(1), longitudes: 1 };
    let a = [Complex::new(1.0_f64, 0.0)];
    let mut map = [0.0_f64];
    let mut scratch = vec![0.0; grid.scratch_len(0)?];
    synthesis(&a, 0, grid, &mut map, &mut scratch)?;
    println!("sample: {:.6} K", map[0]);
    Ok(())
}
```

## Python example

```python
from pyrmathsht import Grid, synthesis
map = synthesis([1+0j], 0, Grid("gauss_legendre", 1, 1))
print(f"sample: {map[0]:.6f} K")
```

Both programs print:

```text
sample: 0.282095 K
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `coefficients` | K | Finite; `(top+1)*(top+2)/2` items; order zero real | Input or length error |
| `top` | degree | 0 through 16384 | Input error |
| `grid` | counts | Gauss rings >= `top+1`; longitudes >= `2*top+1`; each <= 65535 | Input error |
| `map`, `scratch` | K; work slots | Map length = rings * longitudes; work >= `scratch_len(top)` | Length error |

## Errors and what to do

Rust returns `Error::InvalidInput`, `Error::Length` or `Error::Overflow`.
Check the named input. Resize buffers or reduce extreme coefficient magnitudes.
Python allocates buffers and raises `ShtError` or `ShtOverflowError`.

## Pitfalls

Store nonnegative orders, with degree rising within each order.
Use `coefficient_index` to locate an entry. Order-zero imaginary parts must be zero.
Samples run north to south, then by longitude `2*pi*j/longitudes` radians.
A degree-zero coefficient is not the mean temperature.
Use `f64` for more precision than `f32`. Python uses `f64`.
For one point, `synthesis_at` accepts cosine endpoints -1 and 1.

## Related

See [choose a ring grid](choose-a-ring-grid.md), [recover coefficients](recover-coefficients.md)
and [uncertainty](numbers-with-an-uncertainty.md).
Rules: [transform source](../../src/transform.rs) and [grid specification](../../spec/transform_grid.yaml).
The [function list](../pages/functions.md) explains `synthesis` and `synthesis_at`.
