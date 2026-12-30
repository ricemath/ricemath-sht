//! The example of docs/guide/numbers-with-an-uncertainty.md. Its output is on that page.
use ricemath_sht::{Complex, ComplexVariance, Grid, Rings, analysis, analysis_u};

fn main() -> Result<(), ricemath_sht::Error> {
    let grid = Grid { rings: Rings::GaussLegendre(2), longitudes: 4 };
    let map = [10.0_f64, 10.2, 9.8, 10.0, 10.0, 10.2, 9.8, 10.0];
    let mut scratch = [0.0_f64; 256];
    let mut a = [Complex::ZERO];
    analysis(&map, grid, 0, &mut a, &mut scratch)?;
    println!("plain: {:.4}", a[0].re);
    let mut v = [ComplexVariance::ZERO];
    analysis_u(&map, &[0.1], grid, 0, &mut a, &mut v, &mut scratch)?;
    println!("with uncertainty: {:.4} +- {:.4}", a[0].re, v[0].re.sqrt());
    analysis_u(&map, &[0.0], grid, 0, &mut a, &mut v, &mut scratch)?;
    println!("exact: {:.4} +- {:.4}", a[0].re, v[0].re.sqrt());
    Ok(())
}
