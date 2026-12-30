//! The example of docs/guide/numbers-with-an-uncertainty.md. Its output is on that page.
use ricemath_sht::{Complex, ComplexVariance, Grid, Rings, analysis, analysis_u};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout();
    let grid = Grid {
        rings: Rings::GaussLegendre(2),
        longitudes: 4,
    };
    let map = [10.0_f64, 10.2, 9.8, 10.0, 10.0, 10.2, 9.8, 10.0];
    let mut scratch = [0.0_f64; 256];
    let mut a = [Complex::ZERO];
    analysis(&map, grid, 0, &mut a, &mut scratch)?;
    writeln!(out, "plain: {:.4}", a[0].re)?;
    let mut v = [ComplexVariance::ZERO];
    analysis_u(&map, &[0.1], grid, 0, &mut a, &mut v, &mut scratch)?;
    writeln!(
        out,
        "with uncertainty: {:.4} +- {:.4}",
        a[0].re,
        v[0].re.sqrt()
    )?;
    analysis_u(&map, &[0.0], grid, 0, &mut a, &mut v, &mut scratch)?;
    writeln!(out, "exact: {:.4} +- {:.4}", a[0].re, v[0].re.sqrt())?;
    Ok(())
}
