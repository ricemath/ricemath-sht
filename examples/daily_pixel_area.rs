//! Example of daily work: the area of one pixel of an equal-area map of the Earth.
//!
//! Run: `cargo run --offline --example daily_pixel_area`.

use ricemath_sht::equal_area_pixels;
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let n_side = 8;
    let pixels = equal_area_pixels(n_side)?;
    // The radius of the Earth is 6371 km. All pixels have the same area.
    let radius_km = 6371.0_f64;
    let area =
        4.0 * core::f64::consts::PI * radius_km * radius_km / f64::from(u32::try_from(pixels)?);
    let mut out = std::io::stdout().lock();
    writeln!(out, "pixels = {pixels}")?;
    writeln!(out, "area of one pixel = {area:.1} km^2")?;
    Ok(())
}
