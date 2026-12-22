//! Standalone timing driver. Compile with `rustc --cfg test` and the release library.
//! It is not a gate test. Times are observations, not pass conditions.

#[cfg(test)]
fn main() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sht::{Complex, Grid, Rings, analysis, synthesis};
    use std::time::Instant;
    for top in [255_usize, 1023, 4095] {
        let grid = Grid {
            rings: Rings::GaussLegendre(top + 1),
            longitudes: 2 * top + 1,
        };
        let mut a = vec![Complex::new(0.125_f64, 0.0); (top + 1) * (top + 2) / 2];
        let mut map = vec![0.0; (top + 1) * grid.longitudes];
        let mut scratch = vec![0.0; grid.scratch_len(top)?];
        let start = Instant::now();
        synthesis(&a, top, grid, &mut map, &mut scratch)?;
        let synthesis_time = start.elapsed();
        let start = Instant::now();
        analysis(&map, grid, top, &mut a, &mut scratch)?;
        println!(
            "top={top}: synthesis={synthesis_time:?}, analysis={:?}",
            start.elapsed()
        );
    }
    Ok(())
}
